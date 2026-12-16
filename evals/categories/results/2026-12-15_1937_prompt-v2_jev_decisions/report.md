# Categorization eval: 2026-12-15_1937_prompt-v2_jev_decisions

model `jev` on Radius decision models, probability per category, belongs at >= 0.55, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 11 | 2 | 0 | 11/11 | 11/13 | 0 | yes |
| Science News | 9 | 9 | 0 | 1 | 9/10 | 9/9 | 0 | yes |
| AI news | 10 | 6 | 4 | 1 | 6/7 | 6/10 | 0 | yes |
| Tech | 4 | 2 | 2 | 0 | 2/2 | 2/4 | 0 | yes |
| Politics and Economy News | 4 | 4 | 0 | 1 | 4/5 | 4/4 | 0 | yes |
| Food for thought | 9 | 8 | 1 | 1 | 8/9 | 8/9 | 0 | yes |
| Coding tutorials | 5 | 5 | 0 | 2 | 5/7 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.77
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.71
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): p=0.68
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.74
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.59
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.83

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.13
- **Chess gameplays** · Want To Crush The London System? (GothamChess, picked): p=0.49
- **Chess gameplays** · The Caro-Kann Is a Cheat Code Below 2000 (IM Alex Banzea, picked): p=0.51
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.22
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.07
- **AI news** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): p=0.30
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.10
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.24
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.27
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.07

## Thresholds

At 0.55: the scores above. Best by categories passing, then fewest wrong + missed: **0.60** (5 wrong, 12 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 94 | 0 | 0 / 9 |
| 0.10 | 51 | 2 | 0 / 9 |
| 0.15 | 27 | 4 | 3 / 9 |
| 0.20 | 21 | 4 | 4 / 9 |
| 0.25 | 17 | 6 | 4 / 9 |
| 0.30 | 12 | 7 | 6 / 9 |
| 0.35 | 9 | 8 | 7 / 9 |
| 0.40 | 8 | 8 | 7 / 9 |
| 0.45 | 8 | 8 | 7 / 9 |
| 0.50 | 6 | 9 | 8 / 9 |
| 0.55 | 6 | 10 | 8 / 9 |
| 0.60 | 5 | 12 | 9 / 9 |
| 0.65 | 5 | 16 | 9 / 9 |
| 0.70 | 4 | 19 | 9 / 9 |
| 0.75 | 2 | 22 | 9 / 9 |
| 0.80 | 1 | 22 | 9 / 9 |
| 0.85 | 0 | 25 | 9 / 9 |
| 0.90 | 0 | 37 | 9 / 9 |
| 0.95 | 0 | 49 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.4s and 172 output tokens per video on average (475.0 tokens/s here, input included), 58 calls in all.

## Tokens

jev: 58 calls, 151,379 input + 9,976 output tokens, $0.0064 charged
