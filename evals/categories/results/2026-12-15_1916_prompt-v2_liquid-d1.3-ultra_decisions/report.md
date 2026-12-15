# Categorization eval: 2026-12-15_1916_prompt-v2_liquid-d1.3-ultra_decisions

model `liquid/d1.3-ultra` on OpenRouter Decisions (served as `liquid/d1.3-ultra-20261130`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 3 | 13/16 | 13/13 | 0 | no |
| Science News | 9 | 9 | 0 | 1 | 9/10 | 9/9 | 0 | yes |
| AI news | 10 | 8 | 2 | 1 | 8/9 | 8/10 | 0 | yes |
| Tech | 4 | 3 | 1 | 1 | 3/4 | 3/4 | 0 | yes |
| Politics and Economy News | 4 | 3 | 1 | 0 | 3/3 | 3/4 | 0 | yes |
| Food for thought | 9 | 7 | 2 | 2 | 7/9 | 7/9 | 0 | no |
| Coding tutorials | 5 | 5 | 0 | 3 | 5/8 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Chess gameplays** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.51
- **Chess gameplays** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.72
- **Chess gameplays** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.59
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.75
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.84
- **Tech** · ALTMAN'S SINGULARITY is a LIE (Café Kyoto, random): p=0.54
- **Food for thought** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.62
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.69
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.69
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.57
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.89

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.32
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.40
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.19
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.39
- **Politics and Economy News** · The world's most extreme places, explained (Johnny Harris, existing): p=0.49
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.06
- **Food for thought** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.47

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.70** (4 wrong, 11 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 92 | 0 | 0 / 9 |
| 0.10 | 62 | 1 | 0 / 9 |
| 0.15 | 42 | 1 | 2 / 9 |
| 0.20 | 30 | 2 | 2 / 9 |
| 0.25 | 27 | 2 | 2 / 9 |
| 0.30 | 21 | 2 | 3 / 9 |
| 0.35 | 17 | 3 | 3 / 9 |
| 0.40 | 16 | 4 | 3 / 9 |
| 0.45 | 13 | 5 | 4 / 9 |
| 0.50 | 11 | 7 | 6 / 9 |
| 0.55 | 9 | 8 | 6 / 9 |
| 0.60 | 7 | 8 | 7 / 9 |
| 0.65 | 6 | 11 | 8 / 9 |
| 0.70 | 4 | 11 | 9 / 9 |
| 0.75 | 2 | 17 | 9 / 9 |
| 0.80 | 2 | 20 | 9 / 9 |
| 0.85 | 1 | 24 | 9 / 9 |
| 0.90 | 0 | 32 | 9 / 9 |
| 0.95 | 0 | 43 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 0 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

liquid/d1.3-ultra: 58 calls, 130,470 input + 0 output tokens, $0.0055 charged
