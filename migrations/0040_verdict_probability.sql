-- A decision verdict's unrounded probability of belonging; chat verdicts
-- leave it NULL and store their reason instead.
ALTER TABLE video_category_verdicts ADD COLUMN probability REAL;
