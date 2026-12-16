# Categorization eval: 2026-12-15_1927_prompt-v2_typesafe-jev-1.14_decisions

model `typesafe/jev-1.14` on OpenRouter Decisions (served as `typesafe/jev-1.14-20261014`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 12 | 1 | 0 | 12/12 | 12/13 | 0 | yes |
| Science News | 9 | 9 | 0 | 1 | 9/10 | 9/9 | 0 | yes |
| AI news | 10 | 6 | 4 | 1 | 6/7 | 6/10 | 0 | yes |
| Tech | 4 | 2 | 2 | 0 | 2/2 | 2/4 | 0 | yes |
| Politics and Economy News | 4 | 4 | 0 | 1 | 4/5 | 4/4 | 0 | yes |
| Food for thought | 9 | 8 | 1 | 2 | 8/10 | 8/9 | 0 | no |
| Coding tutorials | 5 | 5 | 0 | 1 | 5/6 | 5/5 | 0 | yes |

## Wrong: said yes, labeled no

- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.74
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.72
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): p=0.63
- **Food for thought** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.50
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.75
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.88

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.14
- **Chess gameplays** · Want To Crush The London System? (GothamChess, picked): p=0.44
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.19
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.06
- **AI news** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): p=0.29
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.10
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.28
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.30
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.08

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.55** (5 wrong, 10 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 91 | 0 | 0 / 9 |
| 0.10 | 49 | 2 | 0 / 9 |
| 0.15 | 29 | 4 | 2 / 9 |
| 0.20 | 23 | 5 | 3 / 9 |
| 0.25 | 16 | 5 | 5 / 9 |
| 0.30 | 12 | 7 | 6 / 9 |
| 0.35 | 10 | 8 | 6 / 9 |
| 0.40 | 9 | 8 | 7 / 9 |
| 0.45 | 7 | 9 | 7 / 9 |
| 0.50 | 6 | 9 | 8 / 9 |
| 0.55 | 5 | 10 | 9 / 9 |
| 0.60 | 5 | 12 | 9 / 9 |
| 0.65 | 4 | 13 | 9 / 9 |
| 0.70 | 4 | 18 | 9 / 9 |
| 0.75 | 2 | 21 | 9 / 9 |
| 0.80 | 1 | 23 | 9 / 9 |
| 0.85 | 1 | 29 | 9 / 9 |
| 0.90 | 0 | 37 | 9 / 9 |
| 0.95 | 0 | 51 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.2s and 172 output tokens per video on average (767.4 tokens/s here, input included), 58 calls in all.

## Tokens

typesafe/jev-1.14: 58 calls, 149,792 input + 9,976 output tokens, $0.0063 charged
