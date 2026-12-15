# Categorization eval: 2026-12-15_1912_prompt-v2_google-gemini-decision-1_decisions

model `google/gemini-decision-1` on OpenRouter Decisions (served as `google/gemini-decision-1-20261111`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 5 | 0 | 0 | 5/5 | 5/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 1 | 13/14 | 13/13 | 0 | yes |
| Science News | 9 | 8 | 1 | 2 | 8/10 | 8/9 | 0 | no |
| AI news | 10 | 6 | 4 | 2 | 6/8 | 6/10 | 0 | no |
| Tech | 4 | 2 | 2 | 2 | 2/4 | 2/4 | 0 | no |
| Politics and Economy News | 4 | 3 | 1 | 0 | 3/3 | 3/4 | 0 | yes |
| Food for thought | 9 | 8 | 1 | 2 | 8/10 | 8/9 | 0 | no |
| Coding tutorials | 5 | 5 | 0 | 2 | 5/7 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Chess gameplays** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.64
- **Science News** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.54
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.86
- **AI news** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.66
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.80
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.50
- **Tech** · I tested Claude Duet. Is it worth switching from Grok Bot? (How I AI, existing): p=0.68
- **Food for thought** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.71
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.74
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.52
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.71

## Missed: said no, labeled yes

- **Science News** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.41
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.33
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.33
- **AI news** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): p=0.44
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.07
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.46
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.26
- **Politics and Economy News** · The world's most extreme places, explained (Johnny Harris, existing): p=0.37
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.03

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.75** (2 wrong, 13 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 53 | 1 | 0 / 9 |
| 0.10 | 33 | 2 | 0 / 9 |
| 0.15 | 29 | 2 | 1 / 9 |
| 0.20 | 26 | 2 | 1 / 9 |
| 0.25 | 19 | 2 | 3 / 9 |
| 0.30 | 18 | 3 | 3 / 9 |
| 0.35 | 17 | 5 | 3 / 9 |
| 0.40 | 13 | 6 | 4 / 9 |
| 0.45 | 12 | 8 | 4 / 9 |
| 0.50 | 11 | 9 | 4 / 9 |
| 0.55 | 8 | 9 | 7 / 9 |
| 0.60 | 8 | 10 | 7 / 9 |
| 0.65 | 7 | 11 | 7 / 9 |
| 0.70 | 5 | 13 | 8 / 9 |
| 0.75 | 2 | 13 | 9 / 9 |
| 0.80 | 1 | 15 | 9 / 9 |
| 0.85 | 1 | 19 | 9 / 9 |
| 0.90 | 0 | 25 | 9 / 9 |
| 0.95 | 0 | 38 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 0 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

google/gemini-decision-1: 58 calls, 156,703 input + 0 output tokens, $0.0157 charged
