# Categorization eval: 2026-12-15_1921_prompt-v2_microsoft-microsoft-decision-1.1_decisions

model `microsoft/microsoft-decision-1.1` on OpenRouter Decisions (served as `microsoft/microsoft-decision-1.1-20261117`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 0 | 13/13 | 13/13 | 0 | yes |
| Science News | 9 | 9 | 0 | 2 | 9/11 | 9/9 | 0 | no |
| AI news | 10 | 7 | 3 | 2 | 7/9 | 7/10 | 0 | no |
| Tech | 4 | 4 | 0 | 3 | 4/7 | 4/4 | 0 | no |
| Politics and Economy News | 4 | 4 | 0 | 2 | 4/6 | 4/4 | 0 | no |
| Food for thought | 9 | 8 | 1 | 1 | 8/9 | 8/9 | 0 | yes |
| Coding tutorials | 5 | 5 | 0 | 3 | 5/8 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Science News** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.82
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.96
- **AI news** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.67
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.94
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.82
- **Tech** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.59
- **Tech** · I tested Claude Duet. Is it worth switching from Grok Bot? (How I AI, existing): p=0.74
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): p=0.93
- **Politics and Economy News** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.51
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.87
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.85
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.69
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.95

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.43
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.32
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.47
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.08
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.00

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.85** (5 wrong, 14 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 44 | 1 | 1 / 9 |
| 0.10 | 34 | 2 | 3 / 9 |
| 0.15 | 28 | 2 | 3 / 9 |
| 0.20 | 26 | 2 | 3 / 9 |
| 0.25 | 23 | 2 | 3 / 9 |
| 0.30 | 22 | 2 | 3 / 9 |
| 0.35 | 21 | 3 | 3 / 9 |
| 0.40 | 19 | 3 | 3 / 9 |
| 0.45 | 16 | 4 | 3 / 9 |
| 0.50 | 13 | 5 | 4 / 9 |
| 0.55 | 12 | 7 | 5 / 9 |
| 0.60 | 11 | 7 | 5 / 9 |
| 0.65 | 11 | 8 | 5 / 9 |
| 0.70 | 9 | 10 | 6 / 9 |
| 0.75 | 8 | 11 | 7 / 9 |
| 0.80 | 8 | 11 | 7 / 9 |
| 0.85 | 5 | 14 | 9 / 9 |
| 0.90 | 4 | 18 | 9 / 9 |
| 0.95 | 2 | 25 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 9 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

microsoft/microsoft-decision-1.1: 58 calls, 137,215 input + 522 output tokens, $0.0058 charged
