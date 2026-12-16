# Categorization eval: 2026-12-15_1937_prompt-v2_gpt-6-luna-decisions_decisions

model `gpt-6-luna-decisions` on Radius decision models, probability per category, belongs at >= 0.55, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 0 | 13/13 | 13/13 | 0 | yes |
| Science News | 9 | 9 | 0 | 1 | 9/10 | 9/9 | 0 | yes |
| AI news | 10 | 7 | 3 | 2 | 7/9 | 7/10 | 0 | no |
| Tech | 4 | 2 | 2 | 0 | 2/2 | 2/4 | 0 | yes |
| Politics and Economy News | 4 | 3 | 1 | 0 | 3/3 | 3/4 | 0 | yes |
| Food for thought | 9 | 8 | 1 | 1 | 8/9 | 8/9 | 0 | yes |
| Coding tutorials | 5 | 5 | 0 | 3 | 5/8 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.98
- **AI news** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.94
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.88
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.84
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.80
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.83
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.93

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.02
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.01
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.01
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.02
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.04
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.00
- **Politics and Economy News** · The world's most extreme places, explained (Johnny Harris, existing): p=0.48
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.00

## Thresholds

At 0.55: the scores above. Best by categories passing, then fewest wrong + missed: **0.90** (3 wrong, 11 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 29 | 7 | 3 / 9 |
| 0.10 | 21 | 7 | 3 / 9 |
| 0.15 | 17 | 7 | 3 / 9 |
| 0.20 | 12 | 7 | 5 / 9 |
| 0.25 | 9 | 7 | 7 / 9 |
| 0.30 | 9 | 7 | 7 / 9 |
| 0.35 | 9 | 7 | 7 / 9 |
| 0.40 | 8 | 7 | 7 / 9 |
| 0.45 | 7 | 7 | 7 / 9 |
| 0.50 | 7 | 8 | 7 / 9 |
| 0.55 | 7 | 8 | 7 / 9 |
| 0.60 | 7 | 8 | 7 / 9 |
| 0.65 | 7 | 8 | 7 / 9 |
| 0.70 | 7 | 8 | 7 / 9 |
| 0.75 | 7 | 8 | 7 / 9 |
| 0.80 | 7 | 9 | 7 / 9 |
| 0.85 | 4 | 10 | 8 / 9 |
| 0.90 | 3 | 11 | 9 / 9 |
| 0.95 | 1 | 21 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.4s and 0 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

gpt-6-luna-decisions: 58 calls, 195,999 input + 0 output tokens, $0.0196 charged
