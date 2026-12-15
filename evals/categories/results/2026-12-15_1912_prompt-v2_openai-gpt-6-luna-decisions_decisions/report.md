# Categorization eval: 2026-12-15_1912_prompt-v2_openai-gpt-6-luna-decisions_decisions

model `openai/gpt-6-luna-decisions` on OpenRouter Decisions (served as `openai/gpt-6-luna-decisions-20261006`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 0 | 13/13 | 13/13 | 0 | yes |
| Science News | 9 | 9 | 0 | 1 | 9/10 | 9/9 | 0 | yes |
| AI news | 10 | 7 | 3 | 1 | 7/8 | 7/10 | 0 | yes |
| Tech | 4 | 2 | 2 | 0 | 2/2 | 2/4 | 0 | yes |
| Politics and Economy News | 4 | 3 | 1 | 1 | 3/4 | 3/4 | 0 | yes |
| Food for thought | 9 | 8 | 1 | 1 | 8/9 | 8/9 | 0 | yes |
| Coding tutorials | 5 | 5 | 0 | 3 | 5/8 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.99
- **AI news** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.91
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): p=0.64
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.82
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.75
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.86
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.92

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.02
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.05
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.00
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.01
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.11
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.16
- **Politics and Economy News** · The world's most extreme places, explained (Johnny Harris, existing): p=0.37
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.00

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.90** (3 wrong, 10 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 35 | 4 | 2 / 9 |
| 0.10 | 25 | 5 | 3 / 9 |
| 0.15 | 16 | 6 | 3 / 9 |
| 0.20 | 10 | 7 | 6 / 9 |
| 0.25 | 8 | 7 | 7 / 9 |
| 0.30 | 8 | 7 | 7 / 9 |
| 0.35 | 8 | 7 | 7 / 9 |
| 0.40 | 8 | 8 | 7 / 9 |
| 0.45 | 8 | 8 | 7 / 9 |
| 0.50 | 7 | 8 | 8 / 9 |
| 0.55 | 7 | 8 | 8 / 9 |
| 0.60 | 7 | 8 | 8 / 9 |
| 0.65 | 6 | 8 | 8 / 9 |
| 0.70 | 6 | 8 | 8 / 9 |
| 0.75 | 6 | 8 | 8 / 9 |
| 0.80 | 5 | 9 | 8 / 9 |
| 0.85 | 4 | 10 | 8 / 9 |
| 0.90 | 3 | 10 | 9 / 9 |
| 0.95 | 1 | 20 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 0 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

openai/gpt-6-luna-decisions: 58 calls, 195,882 input + 0 output tokens, $0.0196 charged
