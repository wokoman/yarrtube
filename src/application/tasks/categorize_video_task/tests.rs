use super::*;
use crate::application::tasks::log_capture::{captured_info_lines, captured_log_lines};
use crate::domain::category::{Category, CategoryColor, CategoryName, CategoryPrompt};
use crate::domain::channel::{Channel, ChannelHandle, VideoLimit};
use crate::domain::channel_video::ChannelVideo;
use crate::domain::decision_engine::{DecisionAnswer, DecisionModel, DecisionReply};
use crate::domain::event::{DomainEvent, ScheduledEvent};
use crate::domain::llm_server::{
    Effort, LlmChat, LlmConnection, LlmModel, LlmReply, LlmServer, MIN_CHAT_TIMEOUT, OllamaUrl,
};
use crate::domain::playlist::PlaylistPath;
use crate::domain::preferences::SummaryModel;
use crate::domain::preferences::{
    AiProvider, AnthropicSettings, CategorizationEngine, CategorizationModel, CategorizationPrompt,
    CategorizationSettings, ContextLength, OpenAiSettings, OpenRouterSettings, Preferences,
    SummarySettings, Temperature,
};
use crate::domain::services::{CategorizationResetter, VideoCategoryAssigner, VideoOwnerFinder};
use crate::domain::shared::{Quality, ReconcileInterval};
use crate::domain::video::Chapters;
use crate::domain::video::retry_attempts::MAX_ATTEMPTS;
use crate::domain::video::{
    EpisodeNumber, RetryAttempts, StepState, StepStatus, Subtitles, Video, VideoChapter,
    YoutubeVideoId,
};
use crate::domain::video_category::{
    CategorizationSubject, Verdict, VerdictAuthor, VideoCategories, VideoCategoriesChanged,
    VideoCategoryVerdict,
};
use crate::domain::video_metadata::VideoMetadata;
use crate::domain::video_summary::{SummaryText, VideoSummary};
use crate::infrastructure::repositories::decision_repository::{
    FakeDecisionRepository, rejected_error, unavailable_error,
};
use crate::infrastructure::repositories::llm_server_repository::{
    FakeLlmServerRepository, unreachable_error,
};
use crate::infrastructure::repositories::sqlite_category_repository::{
    CategoryRepository, SqliteCategoryRepository,
};
use crate::infrastructure::repositories::sqlite_channel_repository::{
    ChannelRepository, SqliteChannelRepository,
};
use crate::infrastructure::repositories::sqlite_channel_video_repository::{
    ChannelVideoRepository, SqliteChannelVideoRepository,
};
use crate::infrastructure::repositories::sqlite_playlist_repository::SqlitePlaylistRepository;
use crate::infrastructure::repositories::sqlite_playlist_video_repository::SqlitePlaylistVideoRepository;
use crate::infrastructure::repositories::sqlite_preferences_repository::{
    PreferencesRepository, SqlitePreferencesRepository,
};
use crate::infrastructure::repositories::sqlite_video_categories_repository::{
    SqliteVideoCategoriesRepository, VideoCategoriesRepository,
};
use crate::infrastructure::repositories::sqlite_video_category_verdict_repository::{
    SqliteVideoCategoryVerdictRepository, VideoCategoryVerdictRepository,
};
use crate::infrastructure::repositories::sqlite_video_metadata_repository::{
    SqliteVideoMetadataRepository, VideoMetadataRepository,
};
use crate::infrastructure::repositories::sqlite_video_repository::{
    SqliteVideoRepository, VideoRepository,
};
use crate::infrastructure::repositories::sqlite_video_summary_repository::{
    SqliteVideoSummaryRepository, VideoSummaryRepository,
};
use crate::infrastructure::shared::category_lock::CategoryLock;
use crate::infrastructure::shared::domain_events::event_publisher::{
    EventPublisher, SqliteEventPublisher,
};
use crate::infrastructure::shared::domain_events::event_repository::{
    EventRepository, SqliteEventRepository,
};
use crate::infrastructure::shared::sqlite_connection::TestDatabase;
use crate::infrastructure::shared::system_clock::FixedClock;
use chrono::{DateTime, Utc};
use std::time::Duration;

const YES: &str = r#"{"reason": "A Sicilian game.", "belongs": true}"#;
const NO: &str = r#"{"reason": "A chess game.", "belongs": false}"#;

#[test]
fn it_should_ask_about_every_pending_category_in_one_call() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (sicilian, tech, ai_news) = (
        prompted_category("Sicilian"),
        prompted_category("Tech"),
        prompted_category("AI news"),
    );
    seed(&db, &video, &[&sicilian, &tech, &ai_news]);
    let llm = llm_replying(vec![reply(&answers(&[
        ("Sicilian", YES),
        ("Tech", NO),
        ("AI news", NO),
    ]))]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        asked_categories(&llm),
        vec![vec!["AI news", "Sicilian", "Tech"]]
    );
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &sicilian, Verdict::Yes, "A Sicilian game."),
            ai_verdict(&video, &tech, Verdict::No, "A chess game."),
            ai_verdict(&video, &ai_news, Verdict::No, "A chess game."),
        ])
    );
}

#[test]
fn it_should_categorize_a_video_without_subtitles_from_its_details() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
    let video = uncaptioned_video();
    let sicilian = prompted_category("Sicilian");
    seed_metadata(&db, &video);
    seed_without_summary(&db, &video, &[&sicilian]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        llm.chats(),
        vec![LlmChat {
            model: "qwen3:4b".to_string(),
            system: CategorizationPrompt::shipped().as_str().to_string(),
            user: "Title: Crushing the Sicilian\n\
                       Channel: Some Channel\n\
                       Duration: 30 minutes\n\
                       Chapters:\n\
                       (none)\n\
                       Description: Three online games in the Najdorf Sicilian.\n\
                       Genre: Sports\n\
                       YouTube tags: chess, sicilian\n\
                       No summary: this video has no subtitles, so there is no summary. Answer \"belongs\" false when these details aren't enough to tell.\n\
                       \n\
                       Categories:\n\
                       \n\
                       ### Sicilian\n\
                       The video is about Sicilian.\n\
                       \n\
                       Answer in JSON with one entry per category, keyed by its name: \"reason\", one sentence on what the video covers and how it fits that category, then \"belongs\", true or false."
                .to_string(),
            context_length: 4096,
            temperature: 0.0,
            thinking: true,
            effort: Effort::default(),
            max_output_tokens: 3072,
            timeout: MIN_CHAT_TIMEOUT,
            format: Some(serde_json::json!({
                "type": "object",
                "properties": {
                    "Sicilian": {
                        "type": "object",
                        "properties": {
                            "reason": {"type": "string"},
                            "belongs": {"type": "boolean"},
                        },
                        "required": ["reason", "belongs"],
                    },
                },
                "required": ["Sicilian"],
            })),
        }]
    );
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![ai_verdict(
            &video,
            &sicilian,
            Verdict::Yes,
            "A Sicilian game."
        )]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState::pending().succeed(),
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_skip_a_video_without_subtitles_that_has_no_description_or_tags() {
    let cases: [Option<(&str, &str)>; 2] = [None, Some(("", "Sports"))];

    for case in cases {
        let db = TestDatabase::new();
        let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
        let video = uncaptioned_video();
        if let Some((plot, genre)) = case {
            seed_metadata_with(&db, &video, plot, Some(genre.to_string()), vec![]);
        }
        seed_without_summary(&db, &video, &[&prompted_category("Sicilian")]);
        let task = categorize_video_task(&db, llm.clone());

        let result = run(&task, &video);

        assert_eq!(result, Ok(TaskOutcome::Done));
        assert_eq!(llm.chats(), vec![]);
        assert_eq!(
            SqliteVideoCategoryVerdictRepository::new(db.database())
                .find_many(std::slice::from_ref(&video.id))
                .unwrap(),
            vec![]
        );
        assert_eq!(
            SqliteVideoRepository::new(db.database())
                .find(&video.id)
                .unwrap(),
            Some(video)
        );
    }
}

#[test]
fn it_should_judge_a_video_with_a_summary_from_its_summary_even_with_the_opt_in_on() {
    let db = TestDatabase::new();
    let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
    let video = summarized_video();
    seed_metadata(&db, &video);
    seed(&db, &video, &[&prompted_category("Sicilian")]);
    SqlitePreferencesRepository::new(db.database())
        .save(&categorization_without_summary_on())
        .unwrap();
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        llm.chats(),
        vec![LlmChat {
            model: "qwen3:4b".to_string(),
            system: CategorizationPrompt::shipped().as_str().to_string(),
            user: "Title: Crushing the Sicilian\n\
                       Channel: Some Channel\n\
                       Duration: 30 minutes\n\
                       Chapters:\n\
                       (none)\n\
                       Summary: Three online games in the Najdorf Sicilian.\n\
                       \n\
                       Categories:\n\
                       \n\
                       ### Sicilian\n\
                       The video is about Sicilian.\n\
                       \n\
                       Answer in JSON with one entry per category, keyed by its name: \"reason\", one sentence on what the video covers and how it fits that category, then \"belongs\", true or false."
                .to_string(),
            context_length: 4096,
            temperature: 0.0,
            thinking: true,
            effort: Effort::default(),
            max_output_tokens: 3072,
            timeout: MIN_CHAT_TIMEOUT,
            format: Some(serde_json::json!({
                "type": "object",
                "properties": {
                    "Sicilian": {
                        "type": "object",
                        "properties": {
                            "reason": {"type": "string"},
                            "belongs": {"type": "boolean"},
                        },
                        "required": ["reason", "belongs"],
                    },
                },
                "required": ["Sicilian"],
            })),
        }]
    );
}

#[test]
fn it_should_skip_a_video_without_subtitles_when_the_opt_in_is_off() {
    let db = TestDatabase::new();
    let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
    let video = uncaptioned_video();
    seed_metadata(&db, &video);
    seed_without_summary(&db, &video, &[&prompted_category("Sicilian")]);
    SqlitePreferencesRepository::new(db.database())
        .save(&categorization_on())
        .unwrap();
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(
        SqliteVideoCategoryVerdictRepository::new(db.database())
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(
        SqliteVideoRepository::new(db.database())
            .find(&video.id)
            .unwrap(),
        Some(video)
    );
}

#[test]
fn it_should_skip_a_video_whose_subtitles_are_still_pending() {
    let videos = [
        Video {
            subtitles: Subtitles::checked(None, 0),
            ..uncaptioned_video()
        },
        Video {
            subtitles: Subtitles::checked(Some(fixed_timestamp()), 2),
            ..uncaptioned_video()
        },
    ];

    for video in videos {
        let db = TestDatabase::new();
        let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
        seed_metadata(&db, &video);
        seed_without_summary(&db, &video, &[&prompted_category("Sicilian")]);
        let task = categorize_video_task(&db, llm.clone());

        let result = run(&task, &video);

        assert_eq!(result, Ok(TaskOutcome::Done));
        assert_eq!(llm.chats(), vec![]);
        assert_eq!(
            SqliteVideoCategoryVerdictRepository::new(db.database())
                .find_many(std::slice::from_ref(&video.id))
                .unwrap(),
            vec![]
        );
    }
}

#[test]
fn it_should_categorize_from_the_details_when_the_subtitle_retries_gave_up() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
    let video = Video {
        subtitles: Subtitles::checked(Some(fixed_timestamp()), MAX_ATTEMPTS),
        ..uncaptioned_video()
    };
    let sicilian = prompted_category("Sicilian");
    seed_metadata(&db, &video);
    seed_without_summary(&db, &video, &[&sicilian]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(asked_categories(&llm), vec![vec!["Sicilian"]]);
    let chat = llm.chats().pop().unwrap();
    assert!(
        chat.user
            .contains("Description: Three online games in the Najdorf Sicilian.")
    );
    assert!(chat.user.contains("Genre: Sports"));
    assert!(chat.user.contains("YouTube tags: chess, sicilian"));
    assert!(!chat.user.contains("Summary:"));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![ai_verdict(
            &video,
            &sicilian,
            Verdict::Yes,
            "A Sicilian game."
        )]
    );
}

#[test]
fn it_should_store_a_yes_verdict_and_add_the_category_to_the_video() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_categories_repository = SqliteVideoCategoriesRepository::new(db.database());
    let event_repository =
        SqliteEventRepository::new(db.database(), Arc::new(FixedClock(fixed_timestamp())));
    let video = summarized_video();
    let sicilian = prompted_category("Sicilian");
    seed(&db, &video, &[&sicilian]);
    let task = categorize_video_task(
        &db,
        llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]),
    );

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![ai_verdict(
            &video,
            &sicilian,
            Verdict::Yes,
            "A Sicilian game."
        )]
    );
    assert_eq!(
        video_categories_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![VideoCategories::new(
            video.id.clone(),
            vec![sicilian.id.clone()]
        )]
    );
    assert_eq!(
        event_repository.list_eligible().unwrap(),
        vec![pending_event(
            1,
            DomainEvent::VideoCategoriesChanged(VideoCategoriesChanged {
                video_ids: vec![video.id.as_str().to_string()],
            })
        )]
    );
}

#[test]
fn it_should_store_a_no_verdict_without_changing_the_video_categories() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_categories_repository = SqliteVideoCategoriesRepository::new(db.database());
    let event_repository =
        SqliteEventRepository::new(db.database(), Arc::new(FixedClock(fixed_timestamp())));
    let video = summarized_video();
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    let llm = llm_replying(vec![reply(&answers(&[("Tech", NO)]))]);
    let task = categorize_video_task(&db, llm);

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![ai_verdict(&video, &tech, Verdict::No, "A chess game.")]
    );
    assert_eq!(
        video_categories_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![VideoCategories::none(video.id.clone())]
    );
    assert_eq!(event_repository.list_eligible().unwrap(), vec![]);
}

#[test]
fn it_should_ask_with_the_saved_context_length_temperature_and_thinking() {
    let db = TestDatabase::new();
    let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Sicilian")]);
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            categorization: CategorizationSettings {
                context_length: Some(ContextLength::new(2048).unwrap()),
                temperature: Temperature::new(0.7).unwrap(),
                thinking: false,
                ..categorization_on().categorization
            },
            ..categorization_on()
        })
        .unwrap();
    let task = categorize_video_task(&db, llm.clone());

    run(&task, &video).unwrap();

    assert_eq!(
        llm.chats()
            .into_iter()
            .map(|chat| (
                chat.context_length,
                chat.temperature,
                chat.thinking,
                chat.max_output_tokens
            ))
            .collect::<Vec<_>>(),
        vec![(2048, 0.7, false, 2048)]
    );
}

#[test]
fn it_should_send_the_video_details_and_category_prompts_with_the_categorization_settings() {
    let db = TestDatabase::new();
    let llm = llm_replying(vec![reply(&answers(&[
        ("Chess", YES),
        ("Sicilian", YES),
        ("Tech", NO),
    ]))]);
    let video = Video {
        chapters: Chapters {
            found: Some(vec![VideoChapter {
                start_seconds: 0,
                end_seconds: 60,
                title: "Intro".to_string(),
            }]),
            ..summarized_video().chapters
        },
        ..summarized_video()
    };
    seed(
        &db,
        &video,
        &[
            &prompted_category("Chess"),
            &prompted_category("Sicilian"),
            &prompted_category("Tech"),
        ],
    );
    let task = categorize_video_task(&db, llm.clone());

    run(&task, &video).unwrap();

    let entry = serde_json::json!({
        "type": "object",
        "properties": {
            "reason": {"type": "string"},
            "belongs": {"type": "boolean"},
        },
        "required": ["reason", "belongs"],
    });
    assert_eq!(
        llm.chats(),
        vec![LlmChat {
            model: "qwen3:4b".to_string(),
            system: CategorizationPrompt::shipped().as_str().to_string(),
            user: "Title: Crushing the Sicilian\n\
                       Channel: Some Channel\n\
                       Duration: 30 minutes\n\
                       Chapters:\n\
                       0:00 Intro\n\
                       Summary: Three online games in the Najdorf Sicilian.\n\
                       \n\
                       Categories:\n\
                       \n\
                       ### Chess\n\
                       The video is about Chess.\n\
                       \n\
                       ### Sicilian\n\
                       The video is about Sicilian.\n\
                       \n\
                       ### Tech\n\
                       The video is about Tech.\n\
                       \n\
                       Answer in JSON with one entry per category, keyed by its name: \"reason\", one sentence on what the video covers and how it fits that category, then \"belongs\", true or false."
                .to_string(),
            context_length: 6144,
            temperature: 0.0,
            thinking: true,
            effort: Effort::default(),
            max_output_tokens: 4095,
            timeout: MIN_CHAT_TIMEOUT,
            format: Some(serde_json::json!({
                "type": "object",
                "properties": {"Chess": entry, "Sicilian": entry, "Tech": entry},
                "required": ["Chess", "Sicilian", "Tech"],
            })),
        }]
    );
}

#[test]
fn it_should_cap_the_output_at_3072_for_one_category() {
    let db = TestDatabase::new();
    let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Sicilian")]);
    let task = categorize_video_task(&db, llm.clone());

    run(&task, &video).unwrap();

    assert_eq!(output_caps(&llm), vec![3072]);
}

#[test]
fn it_should_cap_the_output_at_the_context_length() {
    let db = TestDatabase::new();
    let names = NINE_CATEGORIES;
    let llm = llm_replying(vec![reply(&answers(&names.map(|name| (name, NO))))]);
    let video = summarized_video();
    let categories = names.map(prompted_category);
    seed(&db, &video, &categories.each_ref());
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            categorization: CategorizationSettings {
                context_length: Some(ContextLength::new(8192).unwrap()),
                ..categorization_on().categorization
            },
            ..categorization_on()
        })
        .unwrap();
    let task = categorize_video_task(&db, llm.clone());

    run(&task, &video).unwrap();

    assert_eq!(output_caps(&llm), vec![8192]);
}

#[test]
fn it_should_wait_longer_for_a_call_about_more_categories() {
    let timeouts = [&NINE_CATEGORIES[..], &["Sicilian"]].map(|names| {
        let db = TestDatabase::new();
        let entries = names.iter().map(|name| (*name, NO)).collect::<Vec<_>>();
        let llm = llm_replying(vec![reply(&answers(&entries))]);
        let video = summarized_video();
        let categories = names
            .iter()
            .map(|name| prompted_category(name))
            .collect::<Vec<_>>();
        seed(&db, &video, &categories.iter().collect::<Vec<_>>());
        SqlitePreferencesRepository::new(db.database())
            .save(&Preferences {
                categorization: CategorizationSettings {
                    context_length: Some(ContextLength::new(16384).unwrap()),
                    ..categorization_on().categorization
                },
                ..categorization_on()
            })
            .unwrap();
        let task = categorize_video_task(&db, llm.clone());

        run(&task, &video).unwrap();

        llm.chats()
            .iter()
            .map(|chat| chat.timeout)
            .collect::<Vec<_>>()
    });

    assert_eq!(
        timeouts,
        [
            vec![Duration::from_secs(2457)],
            vec![Duration::from_secs(30 * 60)]
        ]
    );
}

#[test]
fn it_should_ask_with_the_auto_context_length() {
    let db = TestDatabase::new();
    let names = NINE_CATEGORIES;
    let llm = llm_replying(vec![reply(&answers(&names.map(|name| (name, NO))))]);
    let video = summarized_video();
    let categories = names.map(prompted_category);
    seed(&db, &video, &categories.each_ref());
    let task = categorize_video_task(&db, llm.clone());

    run(&task, &video).unwrap();

    assert_eq!(
        llm.chats()
            .iter()
            .map(|chat| (chat.context_length, chat.max_output_tokens))
            .collect::<Vec<_>>(),
        vec![(16384, 12285)]
    );
}

#[test]
fn it_should_store_the_usable_answers_of_a_partly_usable_call() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (sicilian, tech) = (prompted_category("Sicilian"), prompted_category("Tech"));
    seed(&db, &video, &[&sicilian, &tech]);
    let llm = llm_replying(vec![
        reply(&answers(&[
            ("Sicilian", YES),
            ("Tech", r#"{"reason": "A chess game."}"#),
        ])),
        reply(&answers(&[("Tech", NO)])),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        asked_categories(&llm),
        vec![vec!["Sicilian", "Tech"], vec!["Tech"]]
    );
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &sicilian, Verdict::Yes, "A Sicilian game."),
            ai_verdict(&video, &tech, Verdict::No, "A chess game."),
        ])
    );
}

#[test]
fn it_should_ask_each_category_alone_when_the_call_hits_the_output_limit() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (chess, sicilian, tech) = (
        prompted_category("Chess"),
        prompted_category("Sicilian"),
        prompted_category("Tech"),
    );
    seed(&db, &video, &[&chess, &sicilian, &tech]);
    let llm = non_thinking_llm_replying(vec![
        Ok(LlmReply {
            stopped_at_limit: true,
            ..reply("").unwrap()
        }),
        reply(&answers(&[("Chess", YES)])),
        reply(&answers(&[("Sicilian", YES)])),
        reply(&answers(&[("Tech", NO)])),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        asked_categories(&llm),
        vec![
            vec!["Chess", "Sicilian", "Tech"],
            vec!["Chess"],
            vec!["Sicilian"],
            vec!["Tech"]
        ]
    );
    assert_eq!(output_caps(&llm), vec![4095, 3072, 3072, 3072]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &chess, Verdict::Yes, "A Sicilian game."),
            ai_verdict(&video, &sicilian, Verdict::Yes, "A Sicilian game."),
            ai_verdict(&video, &tech, Verdict::No, "A chess game."),
        ])
    );
}

#[test]
fn it_should_ask_each_category_alone_when_the_call_is_refused() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (sicilian, tech) = (prompted_category("Sicilian"), prompted_category("Tech"));
    seed(&db, &video, &[&sicilian, &tech]);
    let llm = llm_replying(vec![
        Ok(LlmReply::refused("the prompt is too long")),
        reply(&answers(&[("Sicilian", YES)])),
        reply(&answers(&[("Tech", NO)])),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        asked_categories(&llm),
        vec![vec!["Sicilian", "Tech"], vec!["Sicilian"], vec!["Tech"]]
    );
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &sicilian, Verdict::Yes, "A Sicilian game."),
            ai_verdict(&video, &tech, Verdict::No, "A chess game."),
        ])
    );
}

#[test]
fn it_should_not_fall_back_for_a_single_category() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Sicilian")]);
    let llm = non_thinking_llm_replying(vec![Ok(LlmReply {
        stopped_at_limit: true,
        ..reply("").unwrap()
    })]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::minutes(10),
            reason: "the model couldn't answer for Sicilian (it hit the 3072-token output limit)"
                .to_string(),
        })
    );
    assert_eq!(asked_categories(&llm), vec![vec!["Sicilian"]]);
}

#[test]
fn it_should_count_a_connection_dropped_during_the_fallback_as_a_failed_attempt() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(
        &db,
        &video,
        &[&prompted_category("Sicilian"), &prompted_category("Tech")],
    );
    let llm = llm_replying(vec![
        Ok(LlmReply::refused("the prompt is too long")),
        Err(anyhow::anyhow!("connection reset")),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::minutes(10),
            reason: "connection reset".to_string(),
        })
    );
    assert_eq!(
        asked_categories(&llm),
        vec![vec!["Sicilian", "Tech"], vec!["Sicilian"]]
    );
    assert_eq!(
        SqliteVideoCategoryVerdictRepository::new(db.database())
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(
        SqliteVideoRepository::new(db.database())
            .find(&video.id)
            .unwrap()
            .map(|video| video.categorization),
        Some(StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 1,
                last_failed_at: Some(later()),
            },
        })
    );
}

#[test]
fn it_should_keep_the_other_verdicts_of_a_call_when_one_prompt_changed_during_it() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (sicilian, tech) = (prompted_category("Sicilian"), prompted_category("Tech"));
    seed(&db, &video, &[&sicilian, &tech]);
    let (database, edited) = (
        db.database(),
        tech.clone().with_ai_prompt(Some(
            CategoryPrompt::new("The video is about cooking.")
                .unwrap()
                .unwrap(),
        )),
    );
    let llm = Arc::new(
        FakeLlmServerRepository::new(server_with(thinking_model()))
            .with_replies(vec![reply(&answers(&[("Sicilian", YES), ("Tech", YES)]))])
            .with_on_chat(move || {
                SqliteCategoryRepository::new(database.clone())
                    .update(&edited)
                    .unwrap()
            }),
    );
    let task = categorize_video_task(&db, llm);

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![ai_verdict(
            &video,
            &sicilian,
            Verdict::Yes,
            "A Sicilian game."
        )]
    );
}

#[test]
fn it_should_read_the_answer_after_leaked_thinking() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let sicilian = prompted_category("Sicilian");
    seed(&db, &video, &[&sicilian]);
    let answer = r#"<think>Is {"Sicilian": {"belongs": false}} right?</think>
Sure: {"Sicilian": {"reason": "A Sicilian game.", "belongs": true}}"#;
    let task = categorize_video_task(&db, llm_replying(vec![reply(answer)]));

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![ai_verdict(
            &video,
            &sicilian,
            Verdict::Yes,
            "A Sicilian game."
        )]
    );
}

#[test]
fn it_should_only_ask_about_categories_pending_when_it_runs() {
    let db = TestDatabase::new();
    let category_repository = SqliteCategoryRepository::new(db.database());
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let llm = llm_replying(vec![reply(&answers(&[("Tech", YES)]))]);
    let video = summarized_video();
    let sicilian = prompted_category("Sicilian");
    let tech = unprompted_category("Tech");
    seed(&db, &video, &[&sicilian, &tech]);
    let task = categorize_video_task(&db, llm.clone());
    category_repository.delete(&sicilian.id).unwrap();
    let tech = tech.with_ai_prompt(prompted_category("Tech").ai_prompt);
    category_repository.update(&tech).unwrap();

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(asked_categories(&llm), vec![vec!["Tech"]]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![ai_verdict(&video, &tech, Verdict::Yes, "A Sicilian game.")]
    );
}

#[test]
fn it_should_not_evaluate_a_pair_with_a_user_verdict() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
    let video = summarized_video();
    let sicilian = prompted_category("Sicilian");
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&sicilian, &tech]);
    let user_yes =
        VideoCategoryVerdict::by_user(video.id.clone(), tech.id.clone(), true, fixed_timestamp());
    verdict_repository.save(&user_yes).unwrap();
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(asked_categories(&llm), vec![vec!["Sicilian"]]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &sicilian, Verdict::Yes, "A Sicilian game."),
            user_yes,
        ])
    );
}

#[test]
fn it_should_do_nothing_when_the_conditions_no_longer_hold() {
    let source_off = |db: &TestDatabase| {
        SqliteChannelRepository::new(db.database())
            .update(&my_channel().with_categorization_enabled(false))
            .unwrap()
    };
    let categorization_off = |db: &TestDatabase| {
        SqlitePreferencesRepository::new(db.database())
            .save(&Preferences {
                ai_enabled: false,
                ..categorization_on()
            })
            .unwrap()
    };

    let asked = [source_off, categorization_off].map(|turn_off| {
        let db = TestDatabase::new();
        let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
        let video = summarized_video();
        seed(&db, &video, &[&prompted_category("Sicilian")]);
        let task = categorize_video_task(&db, llm.clone());
        turn_off(&db);

        let result = run(&task, &video);

        (result, asked_categories(&llm))
    });

    assert_eq!(
        asked,
        [
            (Ok(TaskOutcome::Done), vec![]),
            (Ok(TaskOutcome::Done), vec![])
        ]
    );
}

#[test]
fn it_should_skip_the_categorization_when_ai_summaries_are_off() {
    let db = TestDatabase::new();
    let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Sicilian")]);
    let task = categorize_video_task(&db, llm.clone());
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            summaries: SummarySettings {
                enabled: false,
                ..categorization_on().summaries
            },
            ..categorization_on()
        })
        .unwrap();

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(asked_categories(&llm), Vec::<Vec<&str>>::new());
}

#[test]
fn it_should_skip_the_categorization_when_the_source_has_summaries_off() {
    let db = TestDatabase::new();
    let llm = llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]);
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Sicilian")]);
    let task = categorize_video_task(&db, llm.clone());
    SqliteChannelRepository::new(db.database())
        .update(
            &my_channel()
                .with_summaries_enabled(false)
                .with_categorization_enabled(true),
        )
        .unwrap();

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(asked_categories(&llm), Vec::<Vec<&str>>::new());
}

#[test]
fn it_should_not_store_a_verdict_for_a_category_deleted_during_its_call() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_categories_repository = SqliteVideoCategoriesRepository::new(db.database());
    let event_repository =
        SqliteEventRepository::new(db.database(), Arc::new(FixedClock(fixed_timestamp())));
    let video = summarized_video();
    let sicilian = prompted_category("Sicilian");
    seed(&db, &video, &[&sicilian]);
    let (database, deleted) = (db.database(), sicilian.id.clone());
    let llm = Arc::new(
        FakeLlmServerRepository::new(server_with(thinking_model()))
            .with_replies(vec![reply(&answers(&[("Sicilian", YES)]))])
            .with_on_chat(move || {
                SqliteCategoryRepository::new(database.clone())
                    .delete(&deleted)
                    .unwrap()
            }),
    );
    let task = categorize_video_task(&db, llm);

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(
        video_categories_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![VideoCategories::none(video.id.clone())]
    );
    assert_eq!(event_repository.list_eligible().unwrap(), vec![]);
}

#[test]
fn it_should_not_store_a_verdict_for_a_video_removed_during_its_call() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let event_repository =
        SqliteEventRepository::new(db.database(), Arc::new(FixedClock(fixed_timestamp())));
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Sicilian")]);
    let (database, removed) = (db.database(), video.id.clone());
    let llm = Arc::new(
        FakeLlmServerRepository::new(server_with(thinking_model()))
            .with_replies(vec![reply(&answers(&[("Sicilian", YES)]))])
            .with_on_chat(move || {
                SqliteVideoRepository::new(database.clone())
                    .delete(&removed)
                    .unwrap()
            }),
    );
    let task = categorize_video_task(&db, llm);

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(event_repository.list_eligible().unwrap(), vec![]);
}

#[test]
fn it_should_not_override_a_user_verdict_set_during_its_call() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_categories_repository = SqliteVideoCategoriesRepository::new(db.database());
    let video = summarized_video();
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    let user_no =
        VideoCategoryVerdict::by_user(video.id.clone(), tech.id.clone(), false, fixed_timestamp());
    let (database, decided) = (db.database(), user_no.clone());
    let llm = Arc::new(
        FakeLlmServerRepository::new(server_with(thinking_model()))
            .with_replies(vec![reply(&answers(&[("Tech", YES)]))])
            .with_on_chat(move || {
                SqliteVideoCategoryVerdictRepository::new(database.clone())
                    .save(&decided)
                    .unwrap()
            }),
    );
    let task = categorize_video_task(&db, llm);

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![user_no]
    );
    assert_eq!(
        video_categories_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![VideoCategories::none(video.id.clone())]
    );
}

#[test]
fn it_should_not_store_an_answer_to_a_prompt_changed_during_its_call() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    let (database, edited) = (
        db.database(),
        tech.clone().with_ai_prompt(Some(
            CategoryPrompt::new("The video is about cooking.")
                .unwrap()
                .unwrap(),
        )),
    );
    let llm = Arc::new(
        FakeLlmServerRepository::new(server_with(thinking_model()))
            .with_replies(vec![reply(&answers(&[("Tech", YES)]))])
            .with_on_chat(move || {
                SqliteCategoryRepository::new(database.clone())
                    .update(&edited)
                    .unwrap()
            }),
    );
    let task = categorize_video_task(&db, llm);

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
}

#[test]
fn it_should_not_keep_a_verdict_for_a_video_removed_while_it_was_stored() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_categories_repository = SqliteVideoCategoriesRepository::new(db.database());
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Sicilian")]);
    let task = CategorizeVideoTask::new(
        Arc::new(SqliteVideoRepository::new(db.database())),
        Arc::new(VideoCategorizer::new(
            Arc::new(SqlitePreferencesRepository::new(db.database())),
            Arc::new(VideoOwnerFinder::new(
                Arc::new(SqliteChannelVideoRepository::new(db.database())),
                Arc::new(SqlitePlaylistVideoRepository::new(db.database())),
                Arc::new(SqliteChannelRepository::new(db.database())),
                Arc::new(SqlitePlaylistRepository::new(db.database())),
                "/videos",
            )),
            Arc::new(SqliteCategoryRepository::new(db.database())),
            Arc::new(SqliteVideoCategoryVerdictRepository::new(db.database())),
            Arc::new(SqliteVideoSummaryRepository::new(db.database())),
            Arc::new(SqliteVideoMetadataRepository::new(db.database())),
            llm_replying(vec![reply(&answers(&[("Sicilian", YES)]))]),
            VideoCategoryAssigner::new(
                Arc::new(SqliteVideoRepository::new(db.database())),
                Arc::new(SqliteVideoCategoryVerdictRepository::new(db.database())),
                Arc::new(SqliteVideoCategoriesRepository::new(db.database())),
                Arc::new(SqliteCategoryRepository::new(db.database())),
                Arc::new(SqliteChannelVideoRepository::new(db.database())),
                Arc::new(SqlitePlaylistVideoRepository::new(db.database())),
                Arc::new(RemovingVideoOnPublish {
                    publisher: SqliteEventPublisher::new(
                        db.database(),
                        Arc::new(FixedClock(fixed_timestamp())),
                    ),
                    video_repository: SqliteVideoRepository::new(db.database()),
                    video_id: video.id.clone(),
                }),
                Arc::new(CategoryLock::default()),
            ),
            Arc::new(FixedClock(later())),
            Arc::new(SqliteVideoRepository::new(db.database())),
            categorization_resetter(&db),
            Arc::new(FakeDecisionRepository::new(vec![])),
        )),
    );

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(
        video_categories_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![VideoCategories::none(video.id.clone())]
    );
}

#[test]
fn it_should_schedule_the_next_attempt_if_a_category_is_rejected() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    let (sicilian, tech) = (prompted_category("Sicilian"), prompted_category("Tech"));
    seed(&db, &video, &[&sicilian, &tech]);
    let task = categorize_video_task(
        &db,
        llm_replying(vec![
            reply(&answers(&[("Tech", NO)])),
            reply("It might belong."),
        ]),
    );

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::minutes(10),
            reason: "the model couldn't answer for Sicilian (its answer isn't usable)".to_string(),
        })
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Retrying,
                attempts: RetryAttempts {
                    failed: 1,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video.clone()
        })
    );
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![ai_verdict(&video, &tech, Verdict::No, "A chess game.")]
    );
}

#[test]
fn it_should_fail_pending_categories_after_the_eleventh_failed_attempt() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 10,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    let (chess, food) = (prompted_category("Chess"), prompted_category("Food"));
    seed(&db, &video, &[&chess, &food]);
    let task = categorize_video_task(
        &db,
        llm_replying(vec![
            reply(&answers(&[("Chess", NO)])),
            Ok(LlmReply::refused("model is too large")),
        ]),
    );

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &chess, Verdict::No, "A chess game."),
            failed_verdict(&video, &food),
        ])
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Failed,
                attempts: RetryAttempts {
                    failed: 11,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_mark_the_categorization_done_when_nothing_is_rejected() {
    let db = TestDatabase::new();
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 2,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    let chess = prompted_category("Chess");
    seed(&db, &video, &[&chess]);
    let task = categorize_video_task(&db, llm_replying(vec![reply(&answers(&[("Chess", NO)]))]));

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Done,
                attempts: RetryAttempts::default(),
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_mark_the_categorization_done_without_asking_if_nothing_is_pending() {
    let db = TestDatabase::new();
    let video_repository = SqliteVideoRepository::new(db.database());
    let llm = Arc::new(FakeLlmServerRepository::unreachable());
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 2,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    let chess = prompted_category("Chess");
    seed(&db, &video, &[&chess]);
    SqliteVideoCategoryVerdictRepository::new(db.database())
        .save(&VideoCategoryVerdict::by_user(
            video.id.clone(),
            chess.id.clone(),
            true,
            fixed_timestamp(),
        ))
        .unwrap();
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Done,
                attempts: RetryAttempts::default(),
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_retry_only_the_categories_still_pending() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(
        &db,
        &video,
        &[&prompted_category("Sicilian"), &prompted_category("Tech")],
    );
    let first = categorize_video_task(
        &db,
        llm_replying(vec![
            reply(&answers(&[("Sicilian", YES)])),
            reply("It might belong."),
        ]),
    );
    run(&first, &video).unwrap();
    let llm = llm_replying(vec![reply(&answers(&[("Tech", NO)]))]);
    let retry = categorize_video_task(&db, llm.clone());

    let result = run(&retry, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(asked_categories(&llm), vec![vec!["Tech"]]);
}

#[test]
fn it_should_not_mark_a_category_failed_when_the_settings_changed_during_its_attempt() {
    let changes: [fn(&TestDatabase, &Category); 2] = [
        |db, _| {
            SqlitePreferencesRepository::new(db.database())
                .save(&Preferences {
                    categorization: CategorizationSettings {
                        model: CategorizationModel::new("gemma3:4b").unwrap(),
                        ..categorization_on().categorization
                    },
                    ..categorization_on()
                })
                .unwrap()
        },
        |db, category| {
            SqliteCategoryRepository::new(db.database())
                .update(
                    &category.clone().with_ai_prompt(Some(
                        CategoryPrompt::new("The video is about cooking.")
                            .unwrap()
                            .unwrap(),
                    )),
                )
                .unwrap()
        },
    ];

    let verdicts = changes.map(|change| {
        let db = Arc::new(TestDatabase::new());
        let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let video = summarized_video();
        let tech = prompted_category("Tech");
        seed(&db, &video, &[&tech]);
        let (changed_db, changed) = (db.clone(), tech.clone());
        let llm = Arc::new(
            FakeLlmServerRepository::new(server_with(thinking_model()))
                .with_replies(vec![reply("It might belong.")])
                .with_on_chat(move || change(&changed_db, &changed)),
        );
        let task = categorize_video_task(&db, llm);

        run(&task, &video).unwrap();

        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap()
    });

    assert_eq!(verdicts, [vec![], vec![]]);
}

#[test]
fn it_should_not_mark_a_category_failed_when_the_generation_settings_changed_during_its_attempt() {
    let db = Arc::new(TestDatabase::new());
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 10,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    let changed_db = db.clone();
    let llm = Arc::new(
        FakeLlmServerRepository::new(server_with(thinking_model()))
            .with_replies(vec![reply("It might belong.")])
            .with_on_chat(move || {
                SqlitePreferencesRepository::new(changed_db.database())
                    .save(&Preferences {
                        categorization: CategorizationSettings {
                            temperature: Temperature::new(0.5).unwrap(),
                            ..categorization_on().categorization
                        },
                        ..categorization_on()
                    })
                    .unwrap()
            }),
    );
    let task = categorize_video_task(&db, llm);

    run(&task, &video).unwrap();

    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
}

#[test]
fn it_should_put_the_categorization_back_to_pending_when_the_settings_changed_during_its_last_attempt()
 {
    let changes: [fn(&TestDatabase, &Category); 3] = [
        |db, _| {
            SqlitePreferencesRepository::new(db.database())
                .save(&Preferences {
                    categorization: CategorizationSettings {
                        temperature: Temperature::new(0.5).unwrap(),
                        ..categorization_on().categorization
                    },
                    ..categorization_on()
                })
                .unwrap()
        },
        |db, _| {
            SqlitePreferencesRepository::new(db.database())
                .save(&Preferences {
                    categorization: CategorizationSettings {
                        model: CategorizationModel::new("gemma3:4b").unwrap(),
                        ..categorization_on().categorization
                    },
                    ..categorization_on()
                })
                .unwrap()
        },
        |db, category| {
            SqliteCategoryRepository::new(db.database())
                .update(
                    &category.clone().with_ai_prompt(Some(
                        CategoryPrompt::new("The video is about cooking.")
                            .unwrap()
                            .unwrap(),
                    )),
                )
                .unwrap()
        },
    ];
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 10,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    let tech = prompted_category("Tech");

    let outcomes = changes.map(|change| {
        let db = Arc::new(TestDatabase::new());
        seed(&db, &video, &[&tech]);
        let (changed_db, changed) = (db.clone(), tech.clone());
        let llm = Arc::new(
            FakeLlmServerRepository::new(server_with(thinking_model()))
                .with_replies(vec![reply("It might belong.")])
                .with_on_chat(move || change(&changed_db, &changed)),
        );
        let task = categorize_video_task(&db, llm);

        let result = run(&task, &video);

        let stored = SqliteVideoRepository::new(db.database())
            .find(&video.id)
            .unwrap();
        let verdicts = SqliteVideoCategoryVerdictRepository::new(db.database())
            .find_many(std::slice::from_ref(&video.id))
            .unwrap();
        (result, stored, verdicts)
    });

    let pending_again = Some(Video {
        version: 2,
        categorization: StepState::pending(),
        updated_at: later(),
        ..video
    });
    assert_eq!(
        outcomes,
        [
            (Ok(TaskOutcome::Done), pending_again.clone(), vec![]),
            (Ok(TaskOutcome::Done), pending_again.clone(), vec![]),
            (Ok(TaskOutcome::Done), pending_again, vec![])
        ]
    );
}

#[test]
fn it_should_wait_for_ollama_if_it_is_unavailable_for_a_categorization() {
    let unreachable = FakeLlmServerRepository::unreachable();
    let model_missing = FakeLlmServerRepository::new(server_with(LlmModel {
        name: "llama3:8b".to_string(),
        ..thinking_model()
    }));
    let down_during_call = FakeLlmServerRepository::new(server_with(thinking_model()))
        .with_replies(vec![Err(unreachable_error())]);

    let outcomes = [unreachable, model_missing, down_during_call].map(|llm| {
        let db = TestDatabase::new();
        let video = summarized_video();
        seed(&db, &video, &[&prompted_category("Sicilian")]);
        let task = categorize_video_task(&db, Arc::new(llm));

        let result = run(&task, &video);

        let verdicts = SqliteVideoCategoryVerdictRepository::new(db.database())
            .find_many(std::slice::from_ref(&video.id))
            .unwrap();
        let categorization = SqliteVideoRepository::new(db.database())
            .find(&video.id)
            .unwrap()
            .map(|video| video.categorization);
        (result, verdicts, categorization)
    });

    let pending = Some(StepState::pending());
    let wait = |reason: &str| {
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::hours(6),
            reason: reason.to_string(),
        })
    };
    assert_eq!(
        outcomes,
        [
            (
                wait("the LLM provider is unavailable: connection refused"),
                vec![],
                pending
            ),
            (wait("qwen3:4b isn't installed on Ollama"), vec![], pending),
            (
                wait("the LLM provider is unavailable: connection refused"),
                vec![],
                pending
            ),
        ]
    );
}

#[test]
fn it_should_wait_for_ollama_if_the_model_is_missing_with_thinking_off() {
    let db = TestDatabase::new();
    let llm = Arc::new(
        FakeLlmServerRepository::new(server_with(LlmModel {
            name: "llama3:8b".to_string(),
            ..thinking_model()
        }))
        .with_replies(vec![reply(&answers(&[("Sicilian", YES)]))]),
    );
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Sicilian")]);
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            categorization: CategorizationSettings {
                thinking: false,
                ..categorization_on().categorization
            },
            ..categorization_on()
        })
        .unwrap();
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::hours(6),
            reason: "qwen3:4b isn't installed on Ollama".to_string(),
        })
    );
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(
        SqliteVideoRepository::new(db.database())
            .find(&video.id)
            .unwrap(),
        Some(video.clone())
    );
}

#[test]
fn it_should_not_fail_pending_categories_if_ollama_is_down_on_the_eleventh_attempt() {
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 10,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    let (sicilian, tech) = (prompted_category("Sicilian"), prompted_category("Tech"));
    let unreachable = FakeLlmServerRepository::unreachable();
    let model_missing = FakeLlmServerRepository::new(server_with(LlmModel {
        name: "llama3:8b".to_string(),
        ..thinking_model()
    }));
    let down_during_call = FakeLlmServerRepository::new(server_with(thinking_model()))
        .with_replies(vec![Err(unreachable_error())]);
    let down_during_fallback = FakeLlmServerRepository::new(server_with(thinking_model()))
        .with_replies(vec![
            reply(&answers(&[("Sicilian", NO)])),
            Err(unreachable_error()),
        ]);

    let outcomes = [
        unreachable,
        model_missing,
        down_during_call,
        down_during_fallback,
    ]
    .map(|llm| {
        let db = TestDatabase::new();
        seed(&db, &video, &[&sicilian, &tech]);
        let task = categorize_video_task(&db, Arc::new(llm));

        let result = run(&task, &video);

        let verdicts = SqliteVideoCategoryVerdictRepository::new(db.database())
            .find_many(std::slice::from_ref(&video.id))
            .unwrap();
        let categorization = SqliteVideoRepository::new(db.database())
            .find(&video.id)
            .unwrap()
            .map(|video| video.categorization);
        (result, verdicts, categorization)
    });

    let wait = |reason: &str| {
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::hours(6),
            reason: reason.to_string(),
        })
    };
    let unreachable = wait("the LLM provider is unavailable: connection refused");
    let unchanged = Some(video.categorization);
    assert_eq!(
        outcomes,
        [
            (unreachable.clone(), vec![], unchanged),
            (
                wait("qwen3:4b isn't installed on Ollama"),
                vec![],
                unchanged
            ),
            (unreachable.clone(), vec![], unchanged),
            (
                unreachable,
                vec![ai_verdict(&video, &sicilian, Verdict::No, "A chess game.")],
                unchanged
            ),
        ]
    );
}

#[test]
fn it_should_log_each_call_and_each_verdict() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(
        &db,
        &video,
        &[&prompted_category("Sicilian"), &prompted_category("Tech")],
    );
    let task = categorize_video_task(
        &db,
        llm_replying(vec![
            reply(&answers(&[("Sicilian", YES)])),
            reply("It might belong."),
        ]),
    );

    let lines = captured_log_lines(|| {
        run(&task, &video).unwrap();
    });

    let line = |needle: &str| {
        lines
            .iter()
            .find(|line| line.contains(needle))
            .cloned()
            .unwrap_or_default()
    };
    let first_call = line("categories=Sicilian, Tech");
    let fallback_call = line("categories=Tech ");
    let verdict = line("category=Sicilian");
    let rejected = line("ERROR ");
    assert!(first_call.starts_with("INFO asked the model"));
    assert!(first_call.contains(&format!("video_id={}", video.id)));
    assert!(first_call.contains("fallback=false"));
    assert!(first_call.contains("input_tokens=100"));
    assert!(first_call.contains("output_tokens=200"));
    assert!(first_call.contains("thinking=true"));
    assert!(first_call.contains("stopped_at_limit=false"));
    assert!(first_call.contains("duration_seconds="));
    assert!(fallback_call.starts_with("INFO asked the model"));
    assert!(fallback_call.contains("fallback=true"));
    assert!(verdict.starts_with("INFO "));
    assert!(verdict.contains(&format!("video_id={}", video.id)));
    assert!(verdict.contains("verdict=YES"));
    assert!(verdict.contains("reason=A Sicilian game."));
    assert!(rejected.starts_with("ERROR "));
    assert!(rejected.contains("category=Tech"));
    assert!(rejected.contains("reason=its answer isn't usable"));
}

#[test]
fn it_should_log_a_run_summary() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(
        &db,
        &video,
        &[
            &prompted_category("Sicilian"),
            &prompted_category("Tech"),
            &prompted_category("Food"),
        ],
    );
    let task = categorize_video_task(
        &db,
        llm_replying(vec![reply(&answers(&[
            ("Sicilian", YES),
            ("Tech", NO),
            ("Food", NO),
        ]))]),
    );

    let lines = captured_info_lines(|| {
        run(&task, &video).unwrap();
    });

    assert_eq!(
        summary_lines(&lines),
        vec![format!(
            "INFO categorized video video_id={} asked=3 yes=1 no=2 rejected=0",
            video.id
        )]
    );
}

#[test]
fn it_should_count_rejected_categories_in_the_run_summary() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(
        &db,
        &video,
        &[&prompted_category("Sicilian"), &prompted_category("Tech")],
    );
    let task = categorize_video_task(
        &db,
        llm_replying(vec![
            reply(&answers(&[("Sicilian", YES)])),
            reply("It might belong."),
        ]),
    );

    let lines = captured_info_lines(|| {
        run(&task, &video).unwrap();
    });

    assert_eq!(
        summary_lines(&lines),
        vec![format!(
            "INFO categorized video video_id={} asked=2 yes=1 no=0 rejected=1",
            video.id
        )]
    );
}

#[test]
fn it_should_log_the_fallback() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(
        &db,
        &video,
        &[&prompted_category("Sicilian"), &prompted_category("Tech")],
    );
    let task = categorize_video_task(
        &db,
        non_thinking_llm_replying(vec![
            Ok(LlmReply {
                stopped_at_limit: true,
                ..reply("").unwrap()
            }),
            reply(&answers(&[("Sicilian", YES)])),
            reply(&answers(&[("Tech", NO)])),
        ]),
    );

    let lines = captured_log_lines(|| {
        run(&task, &video).unwrap();
    });

    let fallbacks = lines
        .iter()
        .filter(|line| line.starts_with("WARN ") || line.starts_with("ERROR "))
        .filter(|line| !line.contains("stopped at the output limit"))
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(
        fallbacks,
        ["Sicilian", "Tech"].map(|name| format!(
            "WARN the model couldn't answer for a category, asking it alone \
                 video_id={} category={name} reason=it hit the 3072-token output limit",
            video.id
        ))
    );
}

#[test]
fn it_should_ask_again_without_thinking_if_a_single_category_call_thought_past_the_limit() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    let llm = llm_replying(vec![
        thought_past_the_limit(),
        reply(&answers(&[("Tech", NO)])),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(asked_categories(&llm), vec![vec!["Tech"], vec!["Tech"]]);
    assert_eq!(thinking_asked(&llm), vec![true, false]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![ai_verdict(&video, &tech, Verdict::No, "A chess game.")]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Done,
                attempts: RetryAttempts::default(),
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_ask_every_category_again_without_thinking_if_the_call_thought_past_the_limit() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (ai, tech) = (prompted_category("AI"), prompted_category("Tech"));
    seed(&db, &video, &[&ai, &tech]);
    let llm = llm_replying(vec![
        thought_past_the_limit(),
        reply(&answers(&[("AI", YES), ("Tech", NO)])),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        asked_categories(&llm),
        vec![vec!["AI", "Tech"], vec!["AI", "Tech"]]
    );
    assert_eq!(thinking_asked(&llm), vec![true, false]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &ai, Verdict::Yes, "A Sicilian game."),
            ai_verdict(&video, &tech, Verdict::No, "A chess game."),
        ])
    );
}

#[test]
fn it_should_ask_alone_without_thinking_what_the_call_without_thinking_left_unanswered() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (chess, sicilian, tech) = (
        prompted_category("Chess"),
        prompted_category("Sicilian"),
        prompted_category("Tech"),
    );
    seed(&db, &video, &[&chess, &sicilian, &tech]);
    let llm = llm_replying(vec![
        thought_past_the_limit(),
        reply(&answers(&[("Chess", YES), ("Sicilian", YES)])),
        reply(&answers(&[("Tech", NO)])),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        asked_categories(&llm),
        vec![
            vec!["Chess", "Sicilian", "Tech"],
            vec!["Chess", "Sicilian", "Tech"],
            vec!["Tech"]
        ]
    );
    assert_eq!(thinking_asked(&llm), vec![true, false, false]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &chess, Verdict::Yes, "A Sicilian game."),
            ai_verdict(&video, &sicilian, Verdict::Yes, "A Sicilian game."),
            ai_verdict(&video, &tech, Verdict::No, "A chess game."),
        ])
    );
}

#[test]
fn it_should_ask_again_without_thinking_if_a_fallback_call_thought_past_the_limit() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (sicilian, tech) = (prompted_category("Sicilian"), prompted_category("Tech"));
    seed(&db, &video, &[&sicilian, &tech]);
    let llm = llm_replying(vec![
        reply(&answers(&[("Sicilian", YES)])),
        thought_past_the_limit(),
        reply(&answers(&[("Tech", NO)])),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        asked_categories(&llm),
        vec![vec!["Sicilian", "Tech"], vec!["Tech"], vec!["Tech"]]
    );
    assert_eq!(thinking_asked(&llm), vec![true, true, false]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &sicilian, Verdict::Yes, "A Sicilian game."),
            ai_verdict(&video, &tech, Verdict::No, "A chess game."),
        ])
    );
}

#[test]
fn it_should_give_up_at_once_if_the_call_without_thinking_is_rejected() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    let llm = llm_replying(vec![thought_past_the_limit(), stopped_at_the_limit()]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(thinking_asked(&llm), vec![true, false]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![failed_verdict(&video, &tech)]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Failed,
                attempts: RetryAttempts {
                    failed: 1,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_give_up_one_category_and_retry_another_in_the_same_run() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    let (food, tech) = (prompted_category("Food"), prompted_category("Tech"));
    seed(&db, &video, &[&food, &tech]);
    let llm = llm_replying(vec![
        reply("It might belong."),
        reply("It might belong."),
        thought_past_the_limit(),
        stopped_at_the_limit(),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::minutes(10),
            reason: "the model couldn't answer for Food (its answer isn't usable)".to_string(),
        })
    );
    assert_eq!(
        asked_categories(&llm),
        vec![
            vec!["Food", "Tech"],
            vec!["Food"],
            vec!["Tech"],
            vec!["Tech"]
        ]
    );
    assert_eq!(thinking_asked(&llm), vec![true, true, true, false]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![failed_verdict(&video, &tech)]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Retrying,
                attempts: RetryAttempts {
                    failed: 1,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_mark_the_categorization_failed_if_a_category_was_given_up_before() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 1,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    let (food, tech) = (prompted_category("Food"), prompted_category("Tech"));
    seed(&db, &video, &[&food, &tech]);
    verdict_repository
        .save(&failed_verdict(&video, &tech))
        .unwrap();
    let task = categorize_video_task(&db, llm_replying(vec![reply(&answers(&[("Food", NO)]))]));

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            ai_verdict(&video, &food, Verdict::No, "A chess game."),
            failed_verdict(&video, &tech),
        ])
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Failed,
                attempts: RetryAttempts {
                    failed: 2,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_not_give_up_a_category_if_the_settings_changed_during_its_call_without_thinking() {
    let db = Arc::new(TestDatabase::new());
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    let changed_db = db.clone();
    let llm = Arc::new(
        FakeLlmServerRepository::new(server_with(thinking_model()))
            .with_replies(vec![thought_past_the_limit(), stopped_at_the_limit()])
            .with_on_chat(move || {
                SqlitePreferencesRepository::new(changed_db.database())
                    .save(&Preferences {
                        categorization: CategorizationSettings {
                            model: CategorizationModel::new("gemma3:4b").unwrap(),
                            ..categorization_on().categorization
                        },
                        ..categorization_on()
                    })
                    .unwrap()
            }),
    );
    let task = categorize_video_task(&db, llm);

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState::pending(),
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_retry_later_if_a_call_without_thinking_hit_the_limit() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            categorization: CategorizationSettings {
                thinking: false,
                ..categorization_on().categorization
            },
            ..categorization_on()
        })
        .unwrap();
    let llm = llm_replying(vec![stopped_at_the_limit()]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::minutes(10),
            reason: "the model couldn't answer for Tech (it hit the 3072-token output limit)"
                .to_string(),
        })
    );
    assert_eq!(thinking_asked(&llm), vec![false]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Retrying,
                attempts: RetryAttempts {
                    failed: 1,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_log_whether_each_call_thought_and_retried_without_thinking() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    let task = categorize_video_task(
        &db,
        llm_replying(vec![
            thought_past_the_limit(),
            reply(&answers(&[("Tech", NO)])),
        ]),
    );

    let lines = captured_log_lines(|| {
        run(&task, &video).unwrap();
    });

    let calls = lines
        .iter()
        .filter(|line| line.starts_with("INFO asked the model "))
        .map(|line| line.split(" duration_seconds=").next().unwrap().to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        calls,
        [
            ("true", "false", 3072, "true"),
            ("false", "true", 200, "false")
        ]
        .map(|(thinking, retry, output_tokens, stopped)| format!(
            "INFO asked the model video_id={} categories=Tech fallback=false \
             thinking={thinking} retry_without_thinking={retry} input_tokens=100 \
             output_tokens={output_tokens} stopped_at_limit={stopped}",
            video.id
        ))
    );
}

#[test]
fn it_should_log_how_the_output_was_spent_when_a_call_stops_at_the_limit() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    let task = categorize_video_task(
        &db,
        llm_replying(vec![thought_past_the_limit(), stopped_at_the_limit()]),
    );

    let lines = captured_log_lines(|| {
        run(&task, &video).unwrap();
    });

    let limit_stops = lines
        .iter()
        .filter(|line| line.starts_with("WARN the model stopped at the output limit "))
        .cloned()
        .collect::<Vec<_>>();
    let thinking = thought_past_the_limit().unwrap().thinking;
    assert_eq!(
        limit_stops,
        [
            format!(
                "WARN the model stopped at the output limit video_id={} categories=Tech \
                 thinking=true thinking_chars=9000 answer_chars=0 thinking_tail={}",
                video.id,
                &thinking[thinking.len() - 300..]
            ),
            format!(
                "WARN the model stopped at the output limit video_id={} categories=Tech \
                 thinking=false thinking_chars=0 answer_chars=32 thinking_tail=",
                video.id
            ),
        ]
    );
}

#[test]
fn it_should_log_a_category_given_up_at_once() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    let task = categorize_video_task(
        &db,
        llm_replying(vec![thought_past_the_limit(), stopped_at_the_limit()]),
    );

    let lines = captured_log_lines(|| {
        run(&task, &video).unwrap();
    });

    let errors = lines
        .iter()
        .filter(|line| line.starts_with("ERROR "))
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(
        errors,
        [format!(
            "ERROR gave up on a category video_id={} category=Tech \
             reason=it thought past the output limit, then without thinking \
             it hit the 3072-token output limit",
            video.id
        )]
    );
}

#[test]
fn it_should_mark_the_categorization_failed_without_asking_if_only_a_given_up_category_is_left() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 1,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    let (food, tech) = (prompted_category("Food"), prompted_category("Tech"));
    seed(&db, &video, &[&food, &tech]);
    let user_no =
        VideoCategoryVerdict::by_user(video.id.clone(), food.id.clone(), false, fixed_timestamp());
    verdict_repository.save(&user_no).unwrap();
    verdict_repository
        .save(&failed_verdict(&video, &tech))
        .unwrap();
    let llm = llm_replying(vec![]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([user_no, failed_verdict(&video, &tech)])
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Failed,
                attempts: RetryAttempts {
                    failed: 2,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_size_the_anthropic_call_from_a_smaller_context_window() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    SqlitePreferencesRepository::new(db.database())
        .save(&anthropic_categorization_on())
        .unwrap();
    let llm = Arc::new(
        FakeLlmServerRepository::new(LlmServer {
            version: None,
            models: vec![LlmModel {
                name: "claude-haiku-5-5".to_string(),
                display_name: Some("Claude Haiku 5.5".to_string()),
                size_bytes: None,
                thinking: false,
                context_window: Some(64_000),
            }],
        })
        .with_replies(vec![reply(&answers(&[("Tech", NO)]))]),
    );
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        llm.chats()
            .iter()
            .map(|chat| chat.context_length)
            .collect::<Vec<_>>(),
        vec![64_000]
    );
}

#[test]
fn it_should_categorize_with_the_anthropic_model_and_effort() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let names = NINE_CATEGORIES;
    let llm = anthropic_replying(vec![reply(&answers(&names.map(|name| (name, NO))))]);
    let video = summarized_video();
    let categories = names.map(prompted_category);
    seed(&db, &video, &categories.each_ref());
    let preferences = anthropic_categorization_on();
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            anthropic: AnthropicSettings {
                categorization_effort: Effort::High,
                ..preferences.anthropic.clone()
            },
            ..preferences
        })
        .unwrap();
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        llm.chats()
            .iter()
            .map(|chat| (
                chat.model.as_str(),
                chat.effort,
                chat.context_length,
                chat.max_output_tokens,
                chat.thinking,
                chat.format
                    .as_ref()
                    .map(|schema| schema["required"].clone()),
            ))
            .collect::<Vec<_>>(),
        vec![(
            "claude-haiku-5-5",
            Effort::High,
            131_072,
            12285,
            false,
            Some(serde_json::json!(names)),
        )]
    );
    assert_eq!(llm.connections(), vec![LlmConnection::Anthropic]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category(categories.each_ref().map(|category| VideoCategoryVerdict {
            model: Some("claude-haiku-5-5".to_string()),
            ..ai_verdict(&video, category, Verdict::No, "A chess game.")
        }))
    );
}

#[test]
fn it_should_fall_back_per_category_without_dropping_thinking_on_anthropic() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(
        &db,
        &video,
        &[&prompted_category("AI news"), &prompted_category("Tech")],
    );
    SqlitePreferencesRepository::new(db.database())
        .save(&anthropic_categorization_on())
        .unwrap();
    let llm = anthropic_replying(vec![
        stopped_at_the_limit(),
        reply(&answers(&[("AI news", NO)])),
        reply(&answers(&[("Tech", YES)])),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        asked_categories(&llm),
        vec![vec!["AI news", "Tech"], vec!["AI news"], vec!["Tech"]]
    );
    assert_eq!(thinking_asked(&llm), vec![false, false, false]);
}

#[test]
fn it_should_count_an_own_call_limit_stop_as_a_failed_attempt_on_anthropic() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    SqlitePreferencesRepository::new(db.database())
        .save(&anthropic_categorization_on())
        .unwrap();
    let llm = anthropic_replying(vec![stopped_at_the_limit()]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::minutes(10),
            reason: "the model couldn't answer for Tech (it hit the 3072-token output limit)"
                .to_string(),
        })
    );
    assert_eq!(thinking_asked(&llm), vec![false]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Retrying,
                attempts: RetryAttempts {
                    failed: 1,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_fall_back_per_category_without_dropping_thinking_on_openai() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(
        &db,
        &video,
        &[&prompted_category("AI news"), &prompted_category("Tech")],
    );
    SqlitePreferencesRepository::new(db.database())
        .save(&openai_categorization_on())
        .unwrap();
    let llm = openai_replying(vec![
        stopped_at_the_limit(),
        reply(&answers(&[("AI news", NO)])),
        reply(&answers(&[("Tech", YES)])),
    ]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        asked_categories(&llm),
        vec![vec!["AI news", "Tech"], vec!["AI news"], vec!["Tech"]]
    );
    assert_eq!(thinking_asked(&llm), vec![false, false, false]);
}

#[test]
fn it_should_wait_when_anthropic_is_unavailable_for_categorization() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 3,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    seed(&db, &video, &[&prompted_category("Tech")]);
    SqlitePreferencesRepository::new(db.database())
        .save(&anthropic_categorization_on())
        .unwrap();
    let llm = Arc::new(FakeLlmServerRepository::unreachable());
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::hours(6),
            reason: "the LLM provider is unavailable: connection refused".to_string(),
        })
    );
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(video_repository.find(&video.id).unwrap(), Some(video));
}

#[test]
fn it_should_wait_when_openai_is_unavailable_for_categorization() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 3,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    seed(&db, &video, &[&prompted_category("Tech")]);
    SqlitePreferencesRepository::new(db.database())
        .save(&openai_categorization_on())
        .unwrap();
    let llm = Arc::new(FakeLlmServerRepository::unreachable());
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::hours(6),
            reason: "the LLM provider is unavailable: connection refused".to_string(),
        })
    );
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(video_repository.find(&video.id).unwrap(), Some(video));
}

#[test]
fn it_should_wait_when_no_openai_categorization_model_is_saved() {
    let db = TestDatabase::new();
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    let preferences = openai_categorization_on();
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            openai: OpenAiSettings {
                categorization_model: None,
                ..preferences.openai.clone()
            },
            ..preferences
        })
        .unwrap();
    let llm = openai_replying(vec![]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::hours(6),
            reason: "no OpenAI-compatible categorization model is saved".to_string(),
        })
    );
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(video_repository.find(&video.id).unwrap(), Some(video));
}

#[test]
fn it_should_wait_when_the_anthropic_categorization_model_isnt_listed() {
    let db = TestDatabase::new();
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    let preferences = anthropic_categorization_on();
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            anthropic: AnthropicSettings {
                categorization_model: CategorizationModel::new("claude-haiku-4-5").unwrap(),
                ..preferences.anthropic.clone()
            },
            ..preferences
        })
        .unwrap();
    let llm = anthropic_replying(vec![]);
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::hours(6),
            reason: "claude-haiku-4-5 isn't listed by Anthropic".to_string(),
        })
    );
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(video_repository.find(&video.id).unwrap(), Some(video));
}

#[test]
fn it_should_categorize_with_the_decision_model() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (sicilian, tech, food) = (
        prompted_category("Sicilian"),
        prompted_category("Tech"),
        prompted_category("Food"),
    );
    seed(&db, &video, &[&sicilian, &tech, &food]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")]).with_replies(
            vec![decision_reply(&[
                ("food", Some(0.55)),
                ("sicilian", Some(0.54)),
                ("tech", Some(0.9945)),
            ])],
        ),
    );
    let task = decision_categorize_video_task(&db, llm.clone(), decision.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    let requests = decision.requests();
    let [request] = requests.as_slice() else {
        panic!("expected one decision request")
    };
    assert_eq!(request.model, "nace-ai/drex-max-v2");
    assert_eq!(request.state.title, "Crushing the Sicilian");
    assert_eq!(request.state.channel, "Some Channel");
    assert_eq!(request.state.minutes, 30);
    assert_eq!(
        request.state.subject,
        CategorizationSubject::Summary(SummaryText::new(SUMMARY))
    );
    assert_eq!(
        request
            .questions
            .iter()
            .map(|question| question.key.as_str())
            .collect::<Vec<_>>(),
        vec!["food", "sicilian", "tech"]
    );
    assert_eq!(decision.find_calls(), 1);
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            decision_verdict(&video, &food, Verdict::Yes, 0.55),
            decision_verdict(&video, &sicilian, Verdict::No, 0.54),
            decision_verdict(&video, &tech, Verdict::Yes, 0.9945),
        ])
    );
}

#[test]
fn it_should_categorize_a_video_without_subtitles_with_the_decision_model() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = uncaptioned_video();
    let sicilian = prompted_category("Sicilian");
    seed_metadata(&db, &video);
    seed_without_summary(&db, &video, &[&sicilian]);
    let preferences = Preferences {
        categorization: CategorizationSettings {
            without_summary: true,
            ..decisions_preferences(None).categorization
        },
        ..decisions_preferences(Some("nace-ai/drex-max-v2"))
    };
    SqlitePreferencesRepository::new(db.database())
        .save(&preferences)
        .unwrap();
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
            .with_replies(vec![decision_reply(&[("sicilian", Some(0.9))])]),
    );
    let task = decision_categorize_video_task(&db, llm.clone(), decision.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    let requests = decision.requests();
    let [request] = requests.as_slice() else {
        panic!("expected one decision request")
    };
    assert_eq!(
        request.state.subject.state_text(),
        "Description: Three online games in the Najdorf Sicilian.\n\
         Genre: Sports\n\
         YouTube tags: chess, sicilian\n\
         No summary: this video has no subtitles, so there is no summary. Answer \"belongs\" false when these details aren't enough to tell."
    );
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![decision_verdict(&video, &sicilian, Verdict::Yes, 0.9)]
    );
    assert_eq!(llm.chats(), vec![]);
}

#[test]
fn it_should_wait_when_no_decision_model_is_saved() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    save_decisions_preferences(&db, None);
    let llm = llm_replying(vec![]);
    let decision = Arc::new(FakeDecisionRepository::new(vec![decision_model(
        "nace-ai/drex-max-v2",
    )]));
    let task = decision_categorize_video_task(&db, llm.clone(), decision.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::hours(6),
            reason: "no decision model is saved".to_string(),
        })
    );
    assert_eq!(decision.find_calls(), 0);
    assert!(decision.requests().is_empty());
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(video_repository.find(&video.id).unwrap(), Some(video));
}

#[test]
fn it_should_settle_a_categorized_video_without_a_decision_model() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    save_decisions_preferences(&db, None);
    verdict_repository
        .save(&decision_verdict(&video, &tech, Verdict::Yes, 0.9))
        .unwrap();
    let llm = llm_replying(vec![]);
    let decision = Arc::new(FakeDecisionRepository::new(vec![]));
    let task = decision_categorize_video_task(&db, llm, decision.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(decision.find_calls(), 0);
    assert!(decision.requests().is_empty());
}

#[test]
fn it_should_build_one_question_per_category_from_the_rules_and_prompt() {
    let db = TestDatabase::new();
    let video = summarized_video();
    let prompt = "Online chess games.\nBelongs: A real chess game played online.\nDoes not belong: Only a chess puzzle or news.";
    let category = category_with_prompt("Sicilian", prompt);
    seed(&db, &video, &[&category]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
            .with_replies(vec![decision_reply(&[("sicilian", Some(0.9))])]),
    );
    let task = decision_categorize_video_task(&db, llm, decision.clone());

    run(&task, &video).unwrap();

    let question = &decision.requests()[0].questions[0];
    assert_eq!(question.key, "sicilian");
    assert!(
        question
            .instructions
            .starts_with("Does this YouTube video belong in the category \"Sicilian\"?")
    );
    assert!(question.instructions.contains("Online chess games."));
    assert!(question.instructions.contains("Rules:"));
    assert!(
        question
            .instructions
            .contains("- Use only the details given. The video may be in any language.")
    );
    assert!(
        !question
            .instructions
            .contains("You decide which categories")
    );
    assert_eq!(
        question.criteria,
        Some(crate::domain::decision_engine::DecisionCriteria {
            belongs: "A real chess game played online.".to_string(),
            does_not_belong: "Only a chess puzzle or news.".to_string(),
        })
    );
}

#[test]
fn it_should_put_the_whole_prompt_in_instructions_without_belongs_lines() {
    let db = TestDatabase::new();
    let video = summarized_video();
    let category = prompted_category("Sicilian");
    seed(&db, &video, &[&category]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
            .with_replies(vec![decision_reply(&[("sicilian", Some(0.9))])]),
    );
    let task = decision_categorize_video_task(&db, llm, decision.clone());

    run(&task, &video).unwrap();

    let question = &decision.requests()[0].questions[0];
    assert!(
        question
            .instructions
            .contains("The video is about Sicilian.")
    );
    assert_eq!(question.criteria, None);
}

#[test]
fn it_should_use_the_saved_prompt_whole_when_it_has_no_rules_heading() {
    let db = TestDatabase::new();
    let video = summarized_video();
    let category = prompted_category("Sicilian");
    seed(&db, &video, &[&category]);
    let preferences = decisions_preferences(Some("nace-ai/drex-max-v2"));
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            categorization: CategorizationSettings {
                prompt: Some(CategorizationPrompt::new("Saved rubric without heading.").unwrap()),
                ..preferences.categorization.clone()
            },
            ..preferences
        })
        .unwrap();
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
            .with_replies(vec![decision_reply(&[("sicilian", Some(0.9))])]),
    );
    let task = decision_categorize_video_task(&db, llm, decision.clone());

    run(&task, &video).unwrap();

    let question = &decision.requests()[0].questions[0];
    assert!(
        question
            .instructions
            .contains("Saved rubric without heading.")
    );
    assert!(!question.instructions.contains("Rules:"));
    assert_eq!(question.criteria, None);
}

#[test]
fn it_should_keep_the_whole_prompt_when_rules_is_only_mentioned_inline() {
    let db = TestDatabase::new();
    let video = summarized_video();
    let category = prompted_category("Sicilian");
    seed(&db, &video, &[&category]);
    let preferences = decisions_preferences(Some("nace-ai/drex-max-v2"));
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            categorization: CategorizationSettings {
                prompt: Some(
                    CategorizationPrompt::new(
                        "Keep it short; Rules: these are inline notes.\nBe brief.",
                    )
                    .unwrap(),
                ),
                ..preferences.categorization.clone()
            },
            ..preferences
        })
        .unwrap();
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
            .with_replies(vec![decision_reply(&[("sicilian", Some(0.9))])]),
    );
    let task = decision_categorize_video_task(&db, llm, decision.clone());

    run(&task, &video).unwrap();

    let question = &decision.requests()[0].questions[0];
    assert!(
        question
            .instructions
            .contains("Keep it short; Rules: these are inline notes.\nBe brief.")
    );
}

#[test]
fn it_should_suffix_colliding_question_keys() {
    let db = TestDatabase::new();
    let video = summarized_video();
    let (upper, lower, underscore) = (
        prompted_category("AI-News"),
        prompted_category("AI News"),
        prompted_category("AI_News"),
    );
    seed(&db, &video, &[&upper, &lower, &underscore]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")]).with_replies(
            vec![decision_reply(&[
                ("ai_news", Some(0.9)),
                ("ai_news_2", Some(0.1)),
                ("ai_news_3", Some(0.2)),
            ])],
        ),
    );
    let task = decision_categorize_video_task(&db, llm, decision.clone());

    run(&task, &video).unwrap();

    let requests = decision.requests();
    let keys = requests[0]
        .questions
        .iter()
        .map(|question| question.key.as_str())
        .collect::<Vec<_>>();
    assert_eq!(keys, vec!["ai_news", "ai_news_2", "ai_news_3"]);
}

#[test]
fn it_should_ask_a_refused_question_alone_and_store_the_others() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    let (sicilian, tech) = (prompted_category("Sicilian"), prompted_category("Tech"));
    seed(&db, &video, &[&sicilian, &tech]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")]).with_replies(
            vec![
                decision_reply(&[("sicilian", Some(0.91)), ("tech", None)]),
                decision_reply(&[("tech", None)]),
            ],
        ),
    );
    let task = decision_categorize_video_task(&db, llm, decision.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::minutes(10),
            reason: "the model couldn't answer for Tech (its answer isn't usable)".to_string(),
        })
    );
    let requests = decision.requests();
    let keys = requests
        .iter()
        .map(|request| {
            request
                .questions
                .iter()
                .map(|question| question.key.as_str())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(keys, vec![vec!["sicilian", "tech"], vec!["tech"]]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![decision_verdict(&video, &sicilian, Verdict::Yes, 0.91)]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Retrying,
                attempts: RetryAttempts {
                    failed: 1,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_fall_back_per_category_when_the_decision_request_is_rejected() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video = summarized_video();
    let (food, tech) = (prompted_category("Food"), prompted_category("Tech"));
    seed(&db, &video, &[&food, &tech]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")]).with_replies(
            vec![
                Err(rejected_error()),
                decision_reply(&[("food", Some(0.8))]),
                decision_reply(&[("tech", Some(0.2))]),
            ],
        ),
    );
    let task = decision_categorize_video_task(&db, llm.clone(), decision.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    let requests = decision.requests();
    let keys = requests
        .iter()
        .map(|request| {
            request
                .questions
                .iter()
                .map(|question| question.key.as_str())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(keys, vec![vec!["food", "tech"], vec!["food"], vec!["tech"]]);
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category([
            decision_verdict(&video, &food, Verdict::Yes, 0.8),
            decision_verdict(&video, &tech, Verdict::No, 0.2),
        ])
    );
}

#[test]
fn it_should_count_a_rejected_single_decision_request_as_a_failed_attempt() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
            .with_replies(vec![Err(rejected_error())]),
    );
    let task = decision_categorize_video_task(&db, llm, decision.clone());

    let result = run(&task, &video);

    assert!(matches!(
        result,
        Ok(TaskOutcome::RunAgainAt { run_at, .. }) if run_at == later() + chrono::Duration::minutes(10)
    ));
    assert!(matches!(decision.requests().as_slice(), [_]));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Retrying,
                attempts: RetryAttempts {
                    failed: 1,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_give_up_on_the_eleventh_failed_decision_categorization() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = Video {
        categorization: StepState {
            status: StepStatus::Retrying,
            attempts: RetryAttempts {
                failed: 10,
                last_failed_at: Some(fixed_timestamp()),
            },
        },
        ..summarized_video()
    };
    let tech = prompted_category("Tech");
    seed(&db, &video, &[&tech]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
            .with_replies(vec![Err(rejected_error())]),
    );
    let task = decision_categorize_video_task(&db, llm, decision);

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![decision_failed_verdict(&video, &tech)]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Failed,
                attempts: RetryAttempts {
                    failed: 11,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video.clone()
        })
    );
    assert_eq!(
        SqliteVideoCategoriesRepository::new(db.database())
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![VideoCategories::none(video.id.clone())]
    );
}

#[test]
fn it_should_wait_when_openrouter_is_unavailable_for_categorization() {
    for decide_unavailable in [false, true] {
        let db = TestDatabase::new();
        let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
        let video_repository = SqliteVideoRepository::new(db.database());
        let video = summarized_video();
        seed(&db, &video, &[&prompted_category("Tech")]);
        save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
        let llm = llm_replying(vec![]);
        let decision = Arc::new(match decide_unavailable {
            false => FakeDecisionRepository::unreachable(),
            true => FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
                .with_replies(vec![Err(unavailable_error())]),
        });
        let task = decision_categorize_video_task(&db, llm.clone(), decision.clone());

        let result = run(&task, &video);

        assert_eq!(
            result,
            Ok(TaskOutcome::RunAgainAt {
                run_at: later() + chrono::Duration::hours(6),
                reason: match decide_unavailable {
                    false => "the decision engine is unavailable: connection refused".to_string(),
                    true => "the decision engine is unavailable: OpenRouter rejected the key"
                        .to_string(),
                },
            })
        );
        assert_eq!(decision.find_calls(), 1);
        assert_eq!(decision.requests().is_empty(), !decide_unavailable);
        assert_eq!(llm.chats(), vec![]);
        assert_eq!(
            verdict_repository
                .find_many(std::slice::from_ref(&video.id))
                .unwrap(),
            vec![]
        );
        assert_eq!(video_repository.find(&video.id).unwrap(), Some(video));
    }
}

#[test]
fn it_should_wait_when_the_decision_model_isnt_listed() {
    let db = TestDatabase::new();
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(FakeDecisionRepository::new(vec![decision_model(
        "other/model",
    )]));
    let task = decision_categorize_video_task(&db, llm.clone(), decision.clone());

    let result = run(&task, &video);

    assert_eq!(
        result,
        Ok(TaskOutcome::RunAgainAt {
            run_at: later() + chrono::Duration::hours(6),
            reason: "nace-ai/drex-max-v2 isn't listed by OpenRouter".to_string(),
        })
    );
    assert_eq!(decision.find_calls(), 1);
    assert!(decision.requests().is_empty());
    assert_eq!(llm.chats(), vec![]);
    assert_eq!(video_repository.find(&video.id).unwrap(), Some(video));
}

#[test]
fn it_should_count_a_decision_server_fault_as_a_failed_attempt() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let video_repository = SqliteVideoRepository::new(db.database());
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
            .with_replies(vec![Err(anyhow::anyhow!("503 service unavailable"))]),
    );
    let task = decision_categorize_video_task(&db, llm, decision);

    let result = run(&task, &video);

    assert!(matches!(
        result,
        Ok(TaskOutcome::RunAgainAt { run_at, .. }) if run_at == later() + chrono::Duration::minutes(10)
    ));
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        vec![]
    );
    assert_eq!(
        video_repository.find(&video.id).unwrap(),
        Some(Video {
            version: 1,
            categorization: StepState {
                status: StepStatus::Retrying,
                attempts: RetryAttempts {
                    failed: 1,
                    last_failed_at: Some(later()),
                },
            },
            updated_at: later(),
            ..video
        })
    );
}

#[test]
fn it_should_log_the_decision_verdict_with_its_probability() {
    let db = TestDatabase::new();
    let video = summarized_video();
    seed(&db, &video, &[&prompted_category("Tech")]);
    save_decisions_preferences(&db, Some("nace-ai/drex-max-v2"));
    let llm = llm_replying(vec![]);
    let decision = Arc::new(
        FakeDecisionRepository::new(vec![decision_model("nace-ai/drex-max-v2")])
            .with_replies(vec![decision_reply(&[("tech", Some(0.97))])]),
    );
    let task = decision_categorize_video_task(&db, llm, decision);

    let lines = captured_info_lines(|| {
        run(&task, &video).unwrap();
    });

    let line = |needle: &str| {
        lines
            .iter()
            .find(|line| line.contains(needle))
            .cloned()
            .unwrap_or_default()
    };
    let call = line("asked the decision model");
    let verdict = line("category=Tech");
    assert!(call.starts_with("INFO asked the decision model"));
    assert!(call.contains(&format!("video_id={}", video.id)));
    assert!(call.contains("input_tokens=120"));
    assert!(call.contains("output_tokens=30"));
    assert!(call.contains("duration_seconds="));
    assert!(verdict.starts_with("INFO video categorized"));
    assert!(verdict.contains(&format!("video_id={}", video.id)));
    assert!(verdict.contains("verdict=YES"));
    assert!(verdict.contains("probability=0.97"));
}

/// The run's summary lines among captured lines.
#[test]
fn it_should_categorize_with_the_openai_model_effort_and_schema() {
    let db = TestDatabase::new();
    let verdict_repository = SqliteVideoCategoryVerdictRepository::new(db.database());
    let names = NINE_CATEGORIES;
    let llm = openai_replying(vec![reply(&answers(&names.map(|name| (name, NO))))]);
    let video = summarized_video();
    let categories = names.map(prompted_category);
    seed(&db, &video, &categories.each_ref());
    let preferences = openai_categorization_on();
    SqlitePreferencesRepository::new(db.database())
        .save(&Preferences {
            openai: OpenAiSettings {
                categorization_effort: Effort::High,
                ..preferences.openai.clone()
            },
            ..preferences
        })
        .unwrap();
    let task = categorize_video_task(&db, llm.clone());

    let result = run(&task, &video);

    assert_eq!(result, Ok(TaskOutcome::Done));
    assert_eq!(
        llm.chats()
            .iter()
            .map(|chat| (
                chat.model.as_str(),
                chat.effort,
                chat.context_length,
                chat.max_output_tokens,
                chat.thinking,
                chat.format
                    .as_ref()
                    .map(|schema| schema["required"].clone()),
            ))
            .collect::<Vec<_>>(),
        vec![(
            "deepseek-v4.1-flash",
            Effort::High,
            131_072,
            12285,
            false,
            Some(serde_json::json!(names)),
        )]
    );
    assert_eq!(llm.connections(), vec![LlmConnection::OpenAi]);
    assert_eq!(
        verdict_repository
            .find_many(std::slice::from_ref(&video.id))
            .unwrap(),
        by_category(categories.each_ref().map(|category| VideoCategoryVerdict {
            model: Some("deepseek-v4.1-flash".to_string()),
            ..ai_verdict(&video, category, Verdict::No, "A chess game.")
        }))
    );
}

fn summary_lines(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter(|line| line.starts_with("INFO categorized video "))
        .cloned()
        .collect()
}

/// The task over `db`, asking `decision` (and chat `llm`, which should not be called).
fn decision_categorize_video_task(
    db: &TestDatabase,
    llm: Arc<FakeLlmServerRepository>,
    decision: Arc<FakeDecisionRepository>,
) -> CategorizeVideoTask {
    CategorizeVideoTask::new(
        Arc::new(SqliteVideoRepository::new(db.database())),
        Arc::new(VideoCategorizer::new(
            Arc::new(SqlitePreferencesRepository::new(db.database())),
            Arc::new(VideoOwnerFinder::new(
                Arc::new(SqliteChannelVideoRepository::new(db.database())),
                Arc::new(SqlitePlaylistVideoRepository::new(db.database())),
                Arc::new(SqliteChannelRepository::new(db.database())),
                Arc::new(SqlitePlaylistRepository::new(db.database())),
                "/videos",
            )),
            Arc::new(SqliteCategoryRepository::new(db.database())),
            Arc::new(SqliteVideoCategoryVerdictRepository::new(db.database())),
            Arc::new(SqliteVideoSummaryRepository::new(db.database())),
            Arc::new(SqliteVideoMetadataRepository::new(db.database())),
            llm,
            VideoCategoryAssigner::new(
                Arc::new(SqliteVideoRepository::new(db.database())),
                Arc::new(SqliteVideoCategoryVerdictRepository::new(db.database())),
                Arc::new(SqliteVideoCategoriesRepository::new(db.database())),
                Arc::new(SqliteCategoryRepository::new(db.database())),
                Arc::new(SqliteChannelVideoRepository::new(db.database())),
                Arc::new(SqlitePlaylistVideoRepository::new(db.database())),
                Arc::new(SqliteEventPublisher::new(
                    db.database(),
                    Arc::new(FixedClock(fixed_timestamp())),
                )),
                Arc::new(CategoryLock::default()),
            ),
            Arc::new(FixedClock(later())),
            Arc::new(SqliteVideoRepository::new(db.database())),
            categorization_resetter(db),
            decision,
        )),
    )
}

fn decision_model(name: &str) -> DecisionModel {
    DecisionModel {
        name: name.to_string(),
        display_name: "Drex Max v2".to_string(),
        context_window: Some(128_000),
    }
}

fn decision_reply(entries: &[(&str, Option<f64>)]) -> anyhow::Result<DecisionReply> {
    Ok(DecisionReply {
        answers: entries
            .iter()
            .map(|(key, probability)| DecisionAnswer {
                key: (*key).to_string(),
                probability: *probability,
            })
            .collect(),
        input_tokens: 120,
        output_tokens: 30,
        cost_usd: Some(0.001),
    })
}

fn decisions_preferences(model: Option<&str>) -> Preferences {
    Preferences {
        categorization_engine: CategorizationEngine::Decisions,
        openrouter: OpenRouterSettings {
            categorization_model: model.map(|model| CategorizationModel::new(model).unwrap()),
            ..OpenRouterSettings::default()
        },
        ..categorization_on()
    }
}

fn save_decisions_preferences(db: &TestDatabase, model: Option<&str>) {
    SqlitePreferencesRepository::new(db.database())
        .save(&decisions_preferences(model))
        .unwrap();
}

fn category_with_prompt(name: &str, prompt: &str) -> Category {
    Category::create(
        CategoryName::new(name).unwrap(),
        CategoryColor::new(CategoryColor::PALETTE[0]).unwrap(),
        fixed_timestamp(),
    )
    .with_ai_prompt(Some(CategoryPrompt::new(prompt).unwrap().unwrap()))
}

fn decision_verdict(
    video: &Video,
    category: &Category,
    verdict: Verdict,
    probability: f64,
) -> VideoCategoryVerdict {
    VideoCategoryVerdict {
        video_id: video.id.clone(),
        category_id: category.id.clone(),
        verdict,
        decided_by: VerdictAuthor::Ai,
        model: Some("nace-ai/drex-max-v2".to_string()),
        reason: None,
        probability: Some(probability),
        decided_at: later(),
    }
}

fn decision_failed_verdict(video: &Video, category: &Category) -> VideoCategoryVerdict {
    VideoCategoryVerdict {
        video_id: video.id.clone(),
        category_id: category.id.clone(),
        verdict: Verdict::Failed,
        decided_by: VerdictAuthor::Ai,
        model: Some("nace-ai/drex-max-v2".to_string()),
        reason: None,
        probability: None,
        decided_at: later(),
    }
}

/// The task over `db`, asking `llm`.
fn categorize_video_task(
    db: &TestDatabase,
    llm: Arc<FakeLlmServerRepository>,
) -> CategorizeVideoTask {
    CategorizeVideoTask::new(
        Arc::new(SqliteVideoRepository::new(db.database())),
        Arc::new(VideoCategorizer::new(
            Arc::new(SqlitePreferencesRepository::new(db.database())),
            Arc::new(VideoOwnerFinder::new(
                Arc::new(SqliteChannelVideoRepository::new(db.database())),
                Arc::new(SqlitePlaylistVideoRepository::new(db.database())),
                Arc::new(SqliteChannelRepository::new(db.database())),
                Arc::new(SqlitePlaylistRepository::new(db.database())),
                "/videos",
            )),
            Arc::new(SqliteCategoryRepository::new(db.database())),
            Arc::new(SqliteVideoCategoryVerdictRepository::new(db.database())),
            Arc::new(SqliteVideoSummaryRepository::new(db.database())),
            Arc::new(SqliteVideoMetadataRepository::new(db.database())),
            llm,
            VideoCategoryAssigner::new(
                Arc::new(SqliteVideoRepository::new(db.database())),
                Arc::new(SqliteVideoCategoryVerdictRepository::new(db.database())),
                Arc::new(SqliteVideoCategoriesRepository::new(db.database())),
                Arc::new(SqliteCategoryRepository::new(db.database())),
                Arc::new(SqliteChannelVideoRepository::new(db.database())),
                Arc::new(SqlitePlaylistVideoRepository::new(db.database())),
                Arc::new(SqliteEventPublisher::new(
                    db.database(),
                    Arc::new(FixedClock(fixed_timestamp())),
                )),
                Arc::new(CategoryLock::default()),
            ),
            Arc::new(FixedClock(later())),
            Arc::new(SqliteVideoRepository::new(db.database())),
            categorization_resetter(db),
            Arc::new(FakeDecisionRepository::new(vec![])),
        )),
    )
}

fn categorization_resetter(db: &TestDatabase) -> CategorizationResetter {
    CategorizationResetter::new(
        Arc::new(SqliteVideoRepository::new(db.database())),
        Arc::new(SqliteVideoCategoryVerdictRepository::new(db.database())),
        Arc::new(SqliteChannelVideoRepository::new(db.database())),
        Arc::new(SqlitePlaylistVideoRepository::new(db.database())),
        Arc::new(FixedClock(later())),
    )
}

fn run(task: &CategorizeVideoTask, video: &Video) -> Result<TaskOutcome, String> {
    task.handle(&task_for(video))
        .map_err(|error| error.to_string())
}

fn task_for(video: &Video) -> Task {
    Task::CategorizeVideo {
        video_id: video.id.as_str().to_string(),
    }
}

/// Stores `video` with its summary, `my_channel()` with categorization on
/// as its owner, `categories`, and AI categorization on.
fn seed(db: &TestDatabase, video: &Video, categories: &[&Category]) {
    SqliteVideoRepository::new(db.database())
        .insert(video)
        .unwrap();
    seed_channel(db, video, true);
    SqliteVideoSummaryRepository::new(db.database())
        .save(&VideoSummary::create(
            video.id.clone(),
            SummaryText::new(SUMMARY),
            &SummaryModel::default(),
            fixed_timestamp(),
        ))
        .unwrap();
    let category_repository = SqliteCategoryRepository::new(db.database());
    categories
        .iter()
        .for_each(|category| category_repository.insert(category).unwrap());
    SqlitePreferencesRepository::new(db.database())
        .save(&categorization_on())
        .unwrap();
}

/// Stores `my_channel()`, with summaries on and categorization on or off, as
/// the owner of `video`.
fn seed_channel(db: &TestDatabase, video: &Video, categorization_enabled: bool) {
    SqliteChannelRepository::new(db.database())
        .insert(
            &my_channel()
                .with_summaries_enabled(true)
                .with_categorization_enabled(categorization_enabled),
        )
        .unwrap();
    SqliteChannelVideoRepository::new(db.database())
        .save(&ChannelVideo::create(
            my_channel_id(),
            video.id.clone(),
            0,
            fixed_timestamp(),
        ))
        .unwrap();
}

fn categorization_on() -> Preferences {
    Preferences {
        ai_enabled: true,
        ollama_url: Some(OllamaUrl::new("http://mac.local:11434").unwrap()),
        summaries: SummarySettings {
            enabled: true,
            ..SummarySettings::default()
        },
        categorization: CategorizationSettings {
            enabled: true,
            ..CategorizationSettings::default()
        },
        ..Preferences::default()
    }
}

const SUMMARY: &str = "Three online games in the Najdorf Sicilian.";

/// A downloaded, subtitled, summarized 30-minute video.
fn summarized_video() -> Video {
    Video::create(
        YoutubeVideoId::new("yt1").unwrap(),
        "Crushing the Sicilian",
        fixed_timestamp(),
    )
    .mark_downloaded(
        Quality::High,
        "Season 2026/S2026E010101 - Crushing the Sicilian.mp4",
        None,
        Some(1800),
        fixed_timestamp(),
    )
    .mark_subtitles_fetched(
        "Season 2026/S2026E010101 - Crushing the Sicilian.en.srt",
        fixed_timestamp(),
    )
    .mark_summary_generated(fixed_timestamp())
}

/// Stores `video`, `my_channel()` with categorization on as its owner,
/// `categories`, and AI categorization with the without-summary opt-in on.
fn seed_without_summary(db: &TestDatabase, video: &Video, categories: &[&Category]) {
    SqliteVideoRepository::new(db.database())
        .insert(video)
        .unwrap();
    seed_channel(db, video, true);
    let category_repository = SqliteCategoryRepository::new(db.database());
    categories
        .iter()
        .for_each(|category| category_repository.insert(category).unwrap());
    SqlitePreferencesRepository::new(db.database())
        .save(&categorization_without_summary_on())
        .unwrap();
}

fn categorization_without_summary_on() -> Preferences {
    Preferences {
        categorization: CategorizationSettings {
            without_summary: true,
            ..categorization_on().categorization
        },
        ..categorization_on()
    }
}

/// Stores `video`'s metadata with a description, a genre and YouTube tags.
fn seed_metadata(db: &TestDatabase, video: &Video) {
    seed_metadata_with(
        db,
        video,
        "Three online games in the Najdorf Sicilian.",
        Some("Sports".to_string()),
        vec!["chess".to_string(), "sicilian".to_string()],
    );
}

fn seed_metadata_with(
    db: &TestDatabase,
    video: &Video,
    plot: &str,
    genre: Option<String>,
    tags: Vec<String>,
) {
    let directory = tempfile::tempdir().unwrap();
    SqliteVideoMetadataRepository::new(db.database())
        .save(
            &video.id,
            &VideoMetadata::new(
                "Crushing the Sicilian",
                plot,
                "Some Channel",
                "Some Channel",
                fixed_timestamp(),
                genre,
                tags,
                "yt1",
                None,
                "Crushing the Sicilian",
                fixed_timestamp(),
            ),
            &EpisodeNumber::from_columns(2026, 10101).unwrap(),
            &directory.path().join("video.nfo"),
        )
        .unwrap();
}

/// A downloaded 30-minute video whose subtitles are Unavailable, so it has
/// no summary.
fn uncaptioned_video() -> Video {
    Video::create(
        YoutubeVideoId::new("yt1").unwrap(),
        "Crushing the Sicilian",
        fixed_timestamp(),
    )
    .mark_downloaded(
        Quality::High,
        "Season 2026/S2026E010101 - Crushing the Sicilian.mp4",
        None,
        Some(1800),
        fixed_timestamp(),
    )
    .mark_subtitles_unavailable(fixed_timestamp())
}

fn prompted_category(name: &str) -> Category {
    Category::create(
        CategoryName::new(name).unwrap(),
        CategoryColor::new(CategoryColor::PALETTE[0]).unwrap(),
        fixed_timestamp(),
    )
    .with_ai_prompt(Some(
        CategoryPrompt::new(format!("The video is about {name}."))
            .unwrap()
            .unwrap(),
    ))
}

fn unprompted_category(name: &str) -> Category {
    prompted_category(name).with_ai_prompt(None)
}

/// The categories each chat asked about, in order.
fn asked_categories(llm: &FakeLlmServerRepository) -> Vec<Vec<String>> {
    llm.chats()
        .iter()
        .map(|chat| {
            chat.user
                .lines()
                .filter_map(|line| line.strip_prefix("### "))
                .map(str::to_string)
                .collect()
        })
        .collect()
}

/// Whether each chat asked for thinking, in order.
fn thinking_asked(llm: &FakeLlmServerRepository) -> Vec<bool> {
    llm.chats().iter().map(|chat| chat.thinking).collect()
}

/// The output cap of each chat, in order.
fn output_caps(llm: &FakeLlmServerRepository) -> Vec<u32> {
    llm.chats()
        .iter()
        .map(|chat| chat.max_output_tokens)
        .collect()
}

/// The nine categories `evals/categories` measures.
const NINE_CATEGORIES: [&str; 9] = [
    "AI news",
    "Chess gameplays",
    "Coding tutorials",
    "Food for thought",
    "Jobava London",
    "Politics and Economy News",
    "Science News",
    "Sicilian",
    "Tech",
];

/// An answer about each named category, keyed by its name.
fn answers(entries: &[(&str, &str)]) -> String {
    let entries = entries
        .iter()
        .map(|(name, answer)| format!("{name:?}: {answer}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{{{entries}}}")
}

fn ai_verdict(
    video: &Video,
    category: &Category,
    verdict: Verdict,
    reason: &str,
) -> VideoCategoryVerdict {
    VideoCategoryVerdict {
        video_id: video.id.clone(),
        category_id: category.id.clone(),
        verdict,
        decided_by: VerdictAuthor::Ai,
        model: Some("qwen3:4b".to_string()),
        probability: None,
        reason: Some(reason.to_string()),
        decided_at: later(),
    }
}

/// `verdicts` in the order they are found: by category id.
fn by_category<const N: usize>(
    mut verdicts: [VideoCategoryVerdict; N],
) -> Vec<VideoCategoryVerdict> {
    verdicts.sort_by(|a, b| a.category_id.cmp(&b.category_id));
    verdicts.to_vec()
}

fn failed_verdict(video: &Video, category: &Category) -> VideoCategoryVerdict {
    VideoCategoryVerdict {
        reason: None,
        ..ai_verdict(video, category, Verdict::Failed, "")
    }
}

fn pending_event(id: i64, event: DomainEvent) -> ScheduledEvent {
    ScheduledEvent {
        id,
        event_type: event.event_type().to_string(),
        payload: event.payload().to_string(),
        retries: 0,
        run_at: fixed_timestamp(),
        created_at: fixed_timestamp(),
        updated_at: fixed_timestamp(),
        last_error: None,
    }
}

fn my_channel_id() -> ChannelHandle {
    ChannelHandle::new("@somechannel").unwrap()
}

fn my_channel() -> Channel {
    Channel::create(
        my_channel_id(),
        "Some Channel",
        "UC123",
        Quality::High,
        VideoLimit::new(10).unwrap(),
        ReconcileInterval::default_interval(),
        PlaylistPath::new("creators/somechannel").unwrap(),
        None,
        fixed_timestamp(),
    )
}

/// An installed thinking `qwen3:4b` answering `chat` with `replies`, in order.
fn llm_replying(replies: Vec<anyhow::Result<LlmReply>>) -> Arc<FakeLlmServerRepository> {
    Arc::new(FakeLlmServerRepository::new(server_with(thinking_model())).with_replies(replies))
}

/// `llm_replying`, with a model that can't think.
fn non_thinking_llm_replying(
    replies: Vec<anyhow::Result<LlmReply>>,
) -> Arc<FakeLlmServerRepository> {
    Arc::new(
        FakeLlmServerRepository::new(server_with(LlmModel {
            thinking: false,
            ..thinking_model()
        }))
        .with_replies(replies),
    )
}

fn thinking_model() -> LlmModel {
    LlmModel {
        name: "qwen3:4b".to_string(),
        display_name: None,
        size_bytes: Some(1),
        thinking: true,
        context_window: None,
    }
}

fn server_with(model: LlmModel) -> LlmServer {
    LlmServer {
        version: Some("0.40.13".to_string()),
        models: vec![model],
    }
}

fn reply(content: &str) -> anyhow::Result<LlmReply> {
    Ok(LlmReply {
        content: content.to_string(),
        thinking: String::new(),
        input_tokens: 100,
        output_tokens: 200,
        stopped_at_limit: false,
        refusal: None,
        exceeded_context: false,
    })
}

/// A reply that spent the whole output cap thinking, without an answer.
fn thought_past_the_limit() -> anyhow::Result<LlmReply> {
    Ok(LlmReply {
        thinking: "Okay, is it Tech? ".repeat(500),
        output_tokens: 3072,
        stopped_at_limit: true,
        ..reply("").unwrap()
    })
}

/// A reply that stopped at the output limit without thinking.
fn stopped_at_the_limit() -> anyhow::Result<LlmReply> {
    Ok(LlmReply {
        content: r#"{"Tech": {"reason": "It is about"#.to_string(),
        output_tokens: 3072,
        stopped_at_limit: true,
        ..reply("").unwrap()
    })
}

fn fixed_timestamp() -> DateTime<Utc> {
    DateTime::<Utc>::from_timestamp(1_000_000, 0).unwrap()
}

fn later() -> DateTime<Utc> {
    DateTime::<Utc>::from_timestamp(2_000_000, 0).unwrap()
}

/// Publishes through the real outbox, then removes `video_id`: a video
/// removed between its verdict being stored and the categories announced.
struct RemovingVideoOnPublish {
    publisher: SqliteEventPublisher,
    video_repository: SqliteVideoRepository,
    video_id: VideoId,
}

impl EventPublisher for RemovingVideoOnPublish {
    fn publish(&self, event: &DomainEvent) -> anyhow::Result<()> {
        self.publisher.publish(event)?;
        self.video_repository.delete(&self.video_id)
    }
}

/// AI and categorization on, with Anthropic and no Ollama URL.
fn anthropic_categorization_on() -> Preferences {
    Preferences {
        ai_provider: AiProvider::Anthropic,
        ollama_url: None,
        ..categorization_on()
    }
}

/// AI and categorization on, with OpenAI-compatible and no Ollama URL.
fn openai_categorization_on() -> Preferences {
    Preferences {
        ai_provider: AiProvider::OpenAi,
        ollama_url: None,
        openai: OpenAiSettings {
            categorization_model: Some(CategorizationModel::new("deepseek-v4.1-flash").unwrap()),
            ..OpenAiSettings::default()
        },
        ..categorization_on()
    }
}

/// The OpenAI-compatible server listing `deepseek-v4.1-flash`, answering
/// `chat` with `replies`.
fn openai_replying(replies: Vec<anyhow::Result<LlmReply>>) -> Arc<FakeLlmServerRepository> {
    Arc::new(
        FakeLlmServerRepository::new(LlmServer {
            version: None,
            models: vec![LlmModel {
                name: "deepseek-v4.1-flash".to_string(),
                display_name: None,
                size_bytes: None,
                thinking: false,
                context_window: Some(163_840),
            }],
        })
        .with_replies(replies),
    )
}

/// Anthropic listing `claude-haiku-5-5`, answering `chat` with `replies`.
fn anthropic_replying(replies: Vec<anyhow::Result<LlmReply>>) -> Arc<FakeLlmServerRepository> {
    Arc::new(
        FakeLlmServerRepository::new(LlmServer {
            version: None,
            models: vec![LlmModel {
                name: "claude-haiku-5-5".to_string(),
                display_name: Some("Claude Haiku 5.5".to_string()),
                size_bytes: None,
                thinking: false,
                context_window: Some(1_000_000),
            }],
        })
        .with_replies(replies),
    )
}
