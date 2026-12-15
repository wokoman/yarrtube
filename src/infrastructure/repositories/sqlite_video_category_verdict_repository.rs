use crate::domain::category::CategoryId;
use crate::domain::video::VideoId;
use crate::domain::video_category::{Verdict, VerdictAuthor, VideoCategoryVerdict};
use crate::infrastructure::shared::sqlite_connection::Database;
use anyhow::Context;
use chrono::{DateTime, Utc};
use rusqlite::{Connection, Row, params, params_from_iter};
use std::collections::{BTreeSet, HashMap};

const IDS_PER_READ: usize = 500;

/// Each (video, category) pair's verdict, at most one per pair.
pub trait VideoCategoryVerdictRepository: Send + Sync {
    /// Every verdict of `video_ids`, by video then category.
    fn find_many(&self, video_ids: &[VideoId]) -> anyhow::Result<Vec<VideoCategoryVerdict>>;
    /// Every verdict with a probability (decision verdicts), by video then
    /// category.
    fn find_with_probability(&self) -> anyhow::Result<Vec<VideoCategoryVerdict>>;
    /// Replaces the pair's verdict.
    fn save(&self, verdict: &VideoCategoryVerdict) -> anyhow::Result<()>;
    /// Replaces each pair's verdict, all in one transaction.
    fn save_many(&self, verdicts: &[VideoCategoryVerdict]) -> anyhow::Result<()>;
    fn delete_for_video(&self, video_id: &VideoId) -> anyhow::Result<()>;
    fn delete_for_category(&self, category_id: &CategoryId) -> anyhow::Result<()>;
    /// Deletes every `failed` verdict; returns the videos that had one.
    fn delete_failed(&self) -> anyhow::Result<Vec<VideoId>>;
    /// Deletes `category_id`'s `failed` verdicts; returns the videos that
    /// had one.
    fn delete_failed_for_category(&self, category_id: &CategoryId) -> anyhow::Result<Vec<VideoId>>;
    /// `video_id`'s `failed` verdicts.
    fn delete_failed_for_video(&self, video_id: &VideoId) -> anyhow::Result<()>;
    /// Deletes the AI verdicts of `video_ids`; returns the videos that had
    /// one.
    fn delete_ai_for_videos(&self, video_ids: &[VideoId]) -> anyhow::Result<Vec<VideoId>>;
    /// Deletes `category_id`'s AI verdicts; returns the videos that had one.
    fn delete_ai_for_category(&self, category_id: &CategoryId) -> anyhow::Result<Vec<VideoId>>;
    /// How many AI verdicts each category has; categories without any are
    /// absent.
    fn count_ai_by_category(&self) -> anyhow::Result<HashMap<CategoryId, u64>>;
}

/// A `video_category_verdicts` row as read, before its values are parsed
/// into a `VideoCategoryVerdict`.
struct VerdictRow {
    video_id: String,
    category_id: String,
    verdict: String,
    decided_by: String,
    model: Option<String>,
    reason: Option<String>,
    probability: Option<f64>,
    decided_at: String,
}

pub struct SqliteVideoCategoryVerdictRepository {
    db: Database,
}

impl SqliteVideoCategoryVerdictRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }
}

impl VideoCategoryVerdictRepository for SqliteVideoCategoryVerdictRepository {
    fn find_many(&self, video_ids: &[VideoId]) -> anyhow::Result<Vec<VideoCategoryVerdict>> {
        if video_ids.is_empty() {
            return Ok(Vec::new());
        }
        let conn = self.db.read()?;
        let mut verdicts = video_ids
            .chunks(IDS_PER_READ)
            .map(|chunk| Self::query_many(&conn, chunk))
            .collect::<anyhow::Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        verdicts.sort_by(|a, b| {
            (a.video_id.as_str(), a.category_id.as_str())
                .cmp(&(b.video_id.as_str(), b.category_id.as_str()))
        });
        verdicts.dedup_by(|a, b| a.video_id == b.video_id && a.category_id == b.category_id);
        Ok(verdicts)
    }

    fn find_with_probability(&self) -> anyhow::Result<Vec<VideoCategoryVerdict>> {
        let conn = self.db.read()?;
        let mut stmt = conn
            .prepare(
                "SELECT video_id, category_id, verdict, decided_by, model, reason, probability,
                        decided_at
                 FROM video_category_verdicts WHERE probability IS NOT NULL
                 ORDER BY video_id, category_id",
            )
            .context("failed to prepare find verdicts with a probability")?;
        stmt.query_map([], Self::read_row)
            .inspect_err(
                |e| tracing::error!(error = %e, "failed to find verdicts with a probability"),
            )
            .context("failed to find verdicts with a probability")?
            .map(|row| {
                Self::row_to_verdict(row.context("failed to read video category verdict row")?)
            })
            .collect()
    }

    fn save(&self, verdict: &VideoCategoryVerdict) -> anyhow::Result<()> {
        let conn = self.db.write()?;
        Self::upsert(&conn, verdict)
    }

    fn save_many(&self, verdicts: &[VideoCategoryVerdict]) -> anyhow::Result<()> {
        if verdicts.is_empty() {
            return Ok(());
        }
        let mut conn = self.db.write()?;
        let tx = conn
            .transaction()
            .context("failed to begin video category verdicts save")?;
        verdicts
            .iter()
            .try_for_each(|verdict| Self::upsert(&tx, verdict))?;
        tx.commit()
            .context("failed to commit video category verdicts save")
    }

    fn delete_for_video(&self, video_id: &VideoId) -> anyhow::Result<()> {
        self.delete_where("video_id = ?1", &[video_id.as_str()])
    }

    fn delete_for_category(&self, category_id: &CategoryId) -> anyhow::Result<()> {
        self.delete_where("category_id = ?1", &[category_id.as_str()])
    }

    fn delete_failed(&self) -> anyhow::Result<Vec<VideoId>> {
        self.delete_returning_videos("verdict = ?1", &[Verdict::Failed.as_str()])
    }

    fn delete_failed_for_category(&self, category_id: &CategoryId) -> anyhow::Result<Vec<VideoId>> {
        self.delete_returning_videos(
            "verdict = ?1 AND category_id = ?2",
            &[Verdict::Failed.as_str(), category_id.as_str()],
        )
    }

    fn delete_failed_for_video(&self, video_id: &VideoId) -> anyhow::Result<()> {
        self.delete_where(
            "verdict = ?1 AND video_id = ?2",
            &[Verdict::Failed.as_str(), video_id.as_str()],
        )
    }

    fn delete_ai_for_videos(&self, video_ids: &[VideoId]) -> anyhow::Result<Vec<VideoId>> {
        let placeholders = vec!["?"; video_ids.len()].join(", ");
        let values: Vec<&str> = std::iter::once(VerdictAuthor::Ai.as_str())
            .chain(video_ids.iter().map(VideoId::as_str))
            .collect();
        self.delete_returning_videos(
            &format!("decided_by = ?1 AND video_id IN ({placeholders})"),
            &values,
        )
    }

    fn delete_ai_for_category(&self, category_id: &CategoryId) -> anyhow::Result<Vec<VideoId>> {
        self.delete_returning_videos(
            "decided_by = ?1 AND category_id = ?2",
            &[VerdictAuthor::Ai.as_str(), category_id.as_str()],
        )
    }

    fn count_ai_by_category(&self) -> anyhow::Result<HashMap<CategoryId, u64>> {
        let conn = self.db.read()?;
        let mut stmt = conn
            .prepare(
                "SELECT category_id, COUNT(*) FROM video_category_verdicts
                 WHERE decided_by = ?1 GROUP BY category_id",
            )
            .context("failed to prepare count of AI verdicts")?;
        stmt.query_map(params![VerdictAuthor::Ai.as_str()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })
        .inspect_err(|e| tracing::error!(error = %e, "failed to count AI verdicts"))
        .context("failed to count AI verdicts")?
        .map(|row| {
            let (category_id, count) = row.context("failed to read AI verdict count row")?;
            Ok((CategoryId::new(category_id)?, u64::try_from(count)?))
        })
        .collect()
    }
}

impl SqliteVideoCategoryVerdictRepository {
    /// The verdicts of one batch of `video_ids`, by video then category.
    fn query_many(
        conn: &Connection,
        video_ids: &[VideoId],
    ) -> anyhow::Result<Vec<VideoCategoryVerdict>> {
        let placeholders = vec!["?"; video_ids.len()].join(", ");
        let mut stmt = conn
            .prepare(&format!(
                "SELECT video_id, category_id, verdict, decided_by, model, reason, probability,
                        decided_at
                 FROM video_category_verdicts WHERE video_id IN ({placeholders})
                 ORDER BY video_id, category_id"
            ))
            .context("failed to prepare find many video category verdicts")?;
        stmt.query_map(
            params_from_iter(video_ids.iter().map(|id| id.as_str())),
            Self::read_row,
        )
        .inspect_err(|e| tracing::error!(error = %e, "failed to find video category verdicts"))
        .context("failed to find video category verdicts")?
        .map(|row| Self::row_to_verdict(row.context("failed to read video category verdict row")?))
        .collect()
    }

    /// Inserts or replaces the pair's verdict.
    fn upsert(conn: &Connection, verdict: &VideoCategoryVerdict) -> anyhow::Result<()> {
        conn.execute(
            "INSERT INTO video_category_verdicts
                (video_id, category_id, verdict, decided_by, model, reason, probability,
                 decided_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT (video_id, category_id) DO UPDATE SET
                verdict = excluded.verdict,
                decided_by = excluded.decided_by,
                model = excluded.model,
                reason = excluded.reason,
                probability = excluded.probability,
                decided_at = excluded.decided_at",
            params![
                verdict.video_id.as_str(),
                verdict.category_id.as_str(),
                verdict.verdict.as_str(),
                verdict.decided_by.as_str(),
                verdict.model,
                verdict.reason,
                verdict.probability,
                verdict.decided_at.to_rfc3339(),
            ],
        )
        .inspect_err(|e| {
            tracing::error!(video_id = %verdict.video_id, error = %e, "failed to save video category verdict")
        })
        .context("failed to save video category verdict")?;
        Ok(())
    }

    /// Deletes the verdicts matching `predicate`, with `values` as `?1`, `?2`…
    fn delete_where(&self, predicate: &str, values: &[&str]) -> anyhow::Result<()> {
        let conn = self.db.write()?;
        conn.execute(
            &format!("DELETE FROM video_category_verdicts WHERE {predicate}"),
            params_from_iter(values),
        )
        .inspect_err(|e| {
            tracing::error!(predicate, ?values, error = %e, "failed to delete video category verdicts")
        })
        .context("failed to delete video category verdicts")?;
        Ok(())
    }

    /// Deletes the verdicts matching `predicate`, with `values` as `?1`, `?2`…,
    /// returning their videos, each once, in id order.
    fn delete_returning_videos(
        &self,
        predicate: &str,
        values: &[&str],
    ) -> anyhow::Result<Vec<VideoId>> {
        let conn = self.db.write()?;
        let video_ids = conn
            .prepare(&format!(
                "DELETE FROM video_category_verdicts WHERE {predicate} RETURNING video_id"
            ))
            .and_then(|mut stmt| {
                stmt.query_map(params_from_iter(values), |row| row.get::<_, String>(0))?
                    .collect::<rusqlite::Result<BTreeSet<_>>>()
            })
            .inspect_err(|e| {
                tracing::error!(predicate, ?values, error = %e, "failed to delete video category verdicts")
            })
            .context("failed to delete video category verdicts")?;
        video_ids
            .into_iter()
            .map(|id| Ok(VideoId::new(id)?))
            .collect()
    }

    fn read_row(row: &Row<'_>) -> rusqlite::Result<VerdictRow> {
        Ok(VerdictRow {
            video_id: row.get(0)?,
            category_id: row.get(1)?,
            verdict: row.get(2)?,
            decided_by: row.get(3)?,
            model: row.get(4)?,
            reason: row.get(5)?,
            probability: row.get(6)?,
            decided_at: row.get(7)?,
        })
    }

    fn row_to_verdict(row: VerdictRow) -> anyhow::Result<VideoCategoryVerdict> {
        Ok(VideoCategoryVerdict {
            video_id: VideoId::new(row.video_id)?,
            category_id: CategoryId::new(row.category_id)?,
            verdict: Verdict::parse(&row.verdict)?,
            decided_by: VerdictAuthor::parse(&row.decided_by)?,
            model: row.model,
            reason: row.reason,
            probability: row.probability,
            decided_at: DateTime::parse_from_rfc3339(&row.decided_at)
                .context("failed to parse stored decided_at")?
                .with_timezone(&Utc),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::shared::sqlite_connection::TestDatabase;

    #[test]
    fn it_should_save_and_find_verdicts_of_several_videos() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let (chess, funny, other) = (
            ai_verdict("rec1", "chess", Verdict::Yes),
            user_verdict("rec1", "funny", Verdict::No),
            ai_verdict("rec2", "chess", Verdict::Failed),
        );
        let not_asked = ai_verdict("rec3", "chess", Verdict::Yes);
        [&chess, &funny, &other, &not_asked]
            .iter()
            .for_each(|verdict| repository.save(verdict).unwrap());

        let found = repository.find_many(&[video_id("rec1"), video_id("rec2")]);

        assert_eq!(
            found.map_err(|e| e.to_string()),
            Ok(vec![chess, funny, other])
        );
    }

    #[test]
    fn it_should_replace_a_pairs_verdict() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let replacement = user_verdict("rec1", "chess", Verdict::No);
        repository
            .save(&ai_verdict("rec1", "chess", Verdict::Yes))
            .unwrap();

        let result = repository.save(&replacement);

        assert_eq!(result.map_err(|e| e.to_string()), Ok(()));
        assert_eq!(
            repository.find_many(&[video_id("rec1")]).unwrap(),
            vec![replacement]
        );
    }

    #[test]
    fn it_should_delete_a_videos_verdicts() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let kept = ai_verdict("rec2", "chess", Verdict::Yes);
        [
            ai_verdict("rec1", "chess", Verdict::Yes),
            ai_verdict("rec1", "funny", Verdict::No),
            kept.clone(),
        ]
        .iter()
        .for_each(|verdict| repository.save(verdict).unwrap());

        let result = repository.delete_for_video(&video_id("rec1"));

        assert_eq!(result.map_err(|e| e.to_string()), Ok(()));
        assert_eq!(
            repository
                .find_many(&[video_id("rec1"), video_id("rec2")])
                .unwrap(),
            vec![kept]
        );
    }

    #[test]
    fn it_should_delete_a_categorys_verdicts() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let kept = ai_verdict("rec1", "funny", Verdict::No);
        [
            ai_verdict("rec1", "chess", Verdict::Yes),
            kept.clone(),
            ai_verdict("rec2", "chess", Verdict::No),
        ]
        .iter()
        .for_each(|verdict| repository.save(verdict).unwrap());

        let result = repository.delete_for_category(&CategoryId::new("chess").unwrap());

        assert_eq!(result.map_err(|e| e.to_string()), Ok(()));
        assert_eq!(
            repository
                .find_many(&[video_id("rec1"), video_id("rec2")])
                .unwrap(),
            vec![kept]
        );
    }

    #[test]
    fn it_should_delete_only_the_failed_verdicts_of_a_video() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let kept = [
            ai_verdict("rec1", "chess", Verdict::Yes),
            ai_verdict("rec1", "funny", Verdict::No),
            ai_verdict("rec2", "chess", Verdict::Failed),
        ];
        [ai_verdict("rec1", "tech", Verdict::Failed)]
            .iter()
            .chain(&kept)
            .for_each(|verdict| repository.save(verdict).unwrap());

        let result = repository.delete_failed_for_video(&video_id("rec1"));

        assert_eq!(result.map_err(|e| e.to_string()), Ok(()));
        assert_eq!(
            repository
                .find_many(&[video_id("rec1"), video_id("rec2")])
                .unwrap(),
            kept.to_vec()
        );
    }

    #[test]
    fn it_should_delete_only_failed_verdicts() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let kept = [
            ai_verdict("rec1", "chess", Verdict::Yes),
            ai_verdict("rec1", "funny", Verdict::No),
        ];
        [
            ai_verdict("rec1", "tech", Verdict::Failed),
            ai_verdict("rec2", "chess", Verdict::Failed),
        ]
        .iter()
        .chain(&kept)
        .for_each(|verdict| repository.save(verdict).unwrap());

        let result = repository.delete_failed();

        assert_eq!(
            result.map_err(|e| e.to_string()),
            Ok(vec![video_id("rec1"), video_id("rec2")])
        );
        assert_eq!(
            repository
                .find_many(&[video_id("rec1"), video_id("rec2")])
                .unwrap(),
            kept.to_vec()
        );
    }

    #[test]
    fn it_should_delete_the_failed_verdicts_of_one_category() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let kept = [
            ai_verdict("rec1", "tech", Verdict::Failed),
            ai_verdict("rec2", "chess", Verdict::Yes),
        ];
        [ai_verdict("rec1", "chess", Verdict::Failed)]
            .iter()
            .chain(&kept)
            .for_each(|verdict| repository.save(verdict).unwrap());

        let result = repository.delete_failed_for_category(&CategoryId::new("chess").unwrap());

        assert_eq!(
            result.map_err(|e| e.to_string()),
            Ok(vec![video_id("rec1")])
        );
        assert_eq!(
            repository
                .find_many(&[video_id("rec1"), video_id("rec2")])
                .unwrap(),
            kept.to_vec()
        );
    }

    #[test]
    fn it_should_delete_only_ai_verdicts_of_the_given_videos_returning_them() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let kept = [
            user_verdict("rec1", "funny", Verdict::No),
            ai_verdict("rec3", "chess", Verdict::Yes),
            user_verdict("rec4", "chess", Verdict::Yes),
        ];
        [
            ai_verdict("rec1", "chess", Verdict::Yes),
            ai_verdict("rec1", "tech", Verdict::No),
            ai_verdict("rec2", "chess", Verdict::Failed),
        ]
        .iter()
        .chain(&kept)
        .for_each(|verdict| repository.save(verdict).unwrap());

        let deleted = repository.delete_ai_for_videos(&[
            video_id("rec2"),
            video_id("rec1"),
            video_id("rec4"),
        ]);

        assert_eq!(
            deleted.map_err(|e| e.to_string()),
            Ok(vec![video_id("rec1"), video_id("rec2")])
        );
        assert_eq!(
            repository
                .find_many(&["rec1", "rec2", "rec3", "rec4"].map(video_id))
                .unwrap(),
            kept.to_vec()
        );
    }

    #[test]
    fn it_should_delete_only_ai_verdicts_of_a_category_returning_their_videos() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let kept = [
            ai_verdict("rec1", "funny", Verdict::Yes),
            user_verdict("rec3", "chess", Verdict::No),
        ];
        [
            ai_verdict("rec2", "chess", Verdict::No),
            ai_verdict("rec1", "chess", Verdict::Failed),
        ]
        .iter()
        .chain(&kept)
        .for_each(|verdict| repository.save(verdict).unwrap());

        let deleted = repository.delete_ai_for_category(&CategoryId::new("chess").unwrap());

        assert_eq!(
            deleted.map_err(|e| e.to_string()),
            Ok(vec![video_id("rec1"), video_id("rec2")])
        );
        assert_eq!(
            repository
                .find_many(&["rec1", "rec2", "rec3"].map(video_id))
                .unwrap(),
            kept.to_vec()
        );
    }

    #[test]
    fn it_should_count_ai_verdicts_per_category() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        [
            ai_verdict("rec1", "chess", Verdict::Yes),
            ai_verdict("rec2", "chess", Verdict::No),
            ai_verdict("rec3", "chess", Verdict::Failed),
            user_verdict("rec4", "chess", Verdict::Yes),
            ai_verdict("rec1", "funny", Verdict::No),
            user_verdict("rec1", "tech", Verdict::Yes),
        ]
        .iter()
        .for_each(|verdict| repository.save(verdict).unwrap());

        let counts = repository.count_ai_by_category();

        assert_eq!(
            counts.map_err(|e| e.to_string()),
            Ok(HashMap::from([
                (CategoryId::new("chess").unwrap(), 3),
                (CategoryId::new("funny").unwrap(), 1),
            ]))
        );
    }

    #[test]
    fn it_should_round_trip_the_probability_and_keep_the_reason_null() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let decision = decision_verdict("rec1", "chess", Verdict::Yes, 0.97);
        let chat = ai_verdict("rec2", "chess", Verdict::No);
        repository.save(&decision).unwrap();
        repository.save(&chat).unwrap();

        let found = repository.find_many(&[video_id("rec1"), video_id("rec2")]);

        assert_eq!(found.map_err(|e| e.to_string()), Ok(vec![decision, chat]));
    }

    #[test]
    fn it_should_read_only_verdicts_with_a_probability() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let decision = decision_verdict("rec1", "chess", Verdict::Yes, 0.97);
        let chat = ai_verdict("rec2", "chess", Verdict::Yes);
        let failed = ai_verdict("rec3", "chess", Verdict::Failed);
        let user = user_verdict("rec4", "chess", Verdict::No);
        [&decision, &chat, &failed, &user]
            .iter()
            .for_each(|verdict| repository.save(verdict).unwrap());

        let found = repository.find_with_probability();

        assert_eq!(found.map_err(|e| e.to_string()), Ok(vec![decision]));
    }

    #[test]
    fn it_should_save_many_verdicts_in_one_transaction() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let saved = [
            ai_verdict("rec1", "chess", Verdict::Yes),
            ai_verdict("rec1", "funny", Verdict::No),
            ai_verdict("rec2", "chess", Verdict::Failed),
        ];

        repository.save_many(&saved).unwrap();

        assert_eq!(
            repository
                .find_many(&[video_id("rec1"), video_id("rec2")])
                .unwrap(),
            saved
        );
    }

    #[test]
    fn it_should_leave_every_verdict_unchanged_when_one_of_a_rescores_writes_fails() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let mut first = decision_verdict("rec1", "chess", Verdict::Yes, 0.97);
        repository.save_many(&[first.clone()]).unwrap();
        db.connection()
            .execute_batch(
                "CREATE TRIGGER fail_second_verdict BEFORE INSERT ON video_category_verdicts
                 WHEN NEW.video_id = 'rec2'
                 BEGIN SELECT RAISE(ABORT, 'forced failure'); END;",
            )
            .unwrap();
        first.verdict = Verdict::No;
        let failed = repository.save_many(&[
            first.clone(),
            decision_verdict("rec2", "chess", Verdict::No, 0.42),
        ]);

        assert!(failed.is_err());
        assert_eq!(
            repository.find_many(&[video_id("rec1")]).unwrap(),
            vec![VideoCategoryVerdict {
                verdict: Verdict::Yes,
                ..first
            }]
        );
    }

    #[test]
    fn it_should_find_more_verdicts_than_one_query_batch() {
        let db = TestDatabase::new();
        let repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let ids = (0..501)
            .map(|index| video_id(&format!("rec{index}")))
            .collect::<Vec<_>>();
        repository
            .save_many(
                &ids.iter()
                    .map(|id| VideoCategoryVerdict {
                        video_id: id.clone(),
                        ..ai_verdict("rec0", "chess", Verdict::Yes)
                    })
                    .collect::<Vec<_>>(),
            )
            .unwrap();

        let found = repository.find_many(&ids);

        assert_eq!(
            found
                .map(|verdicts| verdicts.len())
                .map_err(|e| e.to_string()),
            Ok(501)
        );
    }

    fn ai_verdict(video: &str, category: &str, verdict: Verdict) -> VideoCategoryVerdict {
        VideoCategoryVerdict {
            video_id: video_id(video),
            category_id: CategoryId::new(category).unwrap(),
            verdict,
            decided_by: VerdictAuthor::Ai,
            model: Some("qwen3:4b".to_string()),
            reason: Some("A Sicilian game.".to_string()),
            probability: None,
            decided_at: DateTime::<Utc>::from_timestamp(1_700_000_000, 0).unwrap(),
        }
    }

    fn user_verdict(video: &str, category: &str, verdict: Verdict) -> VideoCategoryVerdict {
        VideoCategoryVerdict {
            decided_by: VerdictAuthor::User,
            model: None,
            reason: None,
            ..ai_verdict(video, category, verdict)
        }
    }

    fn decision_verdict(
        video: &str,
        category: &str,
        verdict: Verdict,
        probability: f64,
    ) -> VideoCategoryVerdict {
        VideoCategoryVerdict {
            model: Some("nace-ai/drex-max-v2".to_string()),
            reason: None,
            probability: Some(probability),
            ..ai_verdict(video, category, verdict)
        }
    }

    fn video_id(value: &str) -> VideoId {
        VideoId::new(value).unwrap()
    }
}
