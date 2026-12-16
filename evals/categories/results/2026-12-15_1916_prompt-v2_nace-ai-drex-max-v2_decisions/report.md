# Categorization eval: 2026-12-15_1916_prompt-v2_nace-ai-drex-max-v2_decisions

model `nace-ai/drex-max-v2` on OpenRouter Decisions (served as `nace-ai/drex-max-v2-20261214`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 1 | 4/5 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 11 | 2 | 0 | 11/11 | 11/13 | 0 | yes |
| Science News | 9 | 9 | 0 | 1 | 9/10 | 9/9 | 0 | yes |
| AI news | 10 | 9 | 1 | 1 | 9/10 | 9/10 | 0 | yes |
| Tech | 4 | 2 | 2 | 0 | 2/2 | 2/4 | 0 | yes |
| Politics and Economy News | 4 | 4 | 0 | 0 | 4/4 | 4/4 | 0 | yes |
| Food for thought | 9 | 8 | 1 | 1 | 8/9 | 8/9 | 0 | yes |
| Coding tutorials | 5 | 5 | 0 | 3 | 5/8 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Jobava London** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.71
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.98
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.95
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.95
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.63
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.93
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=1.00

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.16
- **Chess gameplays** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.46
- **Chess gameplays** · Want To Crush The London System? (GothamChess, picked): p=0.47
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.13
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.05
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.13
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.02

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.95** (3 wrong, 22 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 63 | 2 | 1 / 9 |
| 0.10 | 32 | 2 | 3 / 9 |
| 0.15 | 22 | 4 | 3 / 9 |
| 0.20 | 15 | 5 | 4 / 9 |
| 0.25 | 13 | 5 | 5 / 9 |
| 0.30 | 11 | 5 | 5 / 9 |
| 0.35 | 9 | 5 | 6 / 9 |
| 0.40 | 9 | 5 | 6 / 9 |
| 0.45 | 8 | 5 | 7 / 9 |
| 0.50 | 7 | 7 | 8 / 9 |
| 0.55 | 7 | 9 | 8 / 9 |
| 0.60 | 7 | 10 | 8 / 9 |
| 0.65 | 6 | 13 | 8 / 9 |
| 0.70 | 6 | 15 | 8 / 9 |
| 0.75 | 5 | 16 | 8 / 9 |
| 0.80 | 5 | 16 | 8 / 9 |
| 0.85 | 5 | 18 | 8 / 9 |
| 0.90 | 5 | 19 | 8 / 9 |
| 0.95 | 3 | 22 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 341 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

nace-ai/drex-max-v2: 58 calls, 134,682 input + 19,790 output tokens, $0.0081 charged
