# Categorization eval: 2026-12-15_1917_prompt-v2_scaledown-classify-1_decisions

model `scaledown/classify-1` on OpenRouter Decisions (served as `scaledown/classify-1-20260928`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 1 | 7/8 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 2 | 13/15 | 13/13 | 0 | no |
| Science News | 9 | 7 | 2 | 2 | 7/9 | 7/9 | 0 | no |
| AI news | 10 | 8 | 2 | 3 | 8/11 | 8/10 | 0 | no |
| Tech | 4 | 3 | 1 | 10 | 3/13 | 3/4 | 0 | no |
| Politics and Economy News | 4 | 3 | 1 | 3 | 3/6 | 3/4 | 0 | no |
| Food for thought | 9 | 8 | 1 | 2 | 8/10 | 8/9 | 0 | no |
| Coding tutorials | 5 | 4 | 1 | 3 | 4/7 | 4/5 | 0 | no |

## Wrong: said yes, labeled no

- **Sicilian** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.50
- **Chess gameplays** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.64
- **Chess gameplays** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.50
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.70
- **Science News** · Creé mi propio Claude Code (para aprender) (BettaTech, existing): p=0.53
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.62
- **AI news** · ALTMAN'S SINGULARITY is a LIE (Café Kyoto, random): p=0.53
- **AI news** · But what is cross-entropy? | Compression is Intelligence Part 2 (3Blue1Brown, existing): p=0.57
- **Tech** · ALTMAN'S SINGULARITY is a LIE (Café Kyoto, random): p=0.73
- **Tech** · kimi k3.1 changes everything... (David Ondrej, random): p=0.68
- **Tech** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.53
- **Tech** · This DeepSeek v4.1 is powerful and uncensored, let's run it (David Ondrej, random): p=0.64
- **Tech** · I tested 4 AI agents on 9 real tasks. Here’s who won. (How I AI, random): p=0.66
- **Tech** · Professor Moriarty and the Physics of Holodecks - Sixty Symbols (Sixty Symbols, random): p=0.57
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.64
- **Tech** · Grok Bot is more useful than I thought (Brian Casel, random): p=0.64
- **Tech** · I tested Claude Duet. Is it worth switching from Grok Bot? (How I AI, existing): p=0.73
- **Tech** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.75
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): p=0.60
- **Politics and Economy News** · Contra el colapso: futuro más allá del fin (Alba Lafarga, random): p=0.59
- **Politics and Economy News** · ¿Hay futuro en el capitalismo? (Alba Lafarga, existing): p=0.73
- **Food for thought** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.54
- **Food for thought** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.50
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.56
- **Coding tutorials** · This DeepSeek v4.1 is powerful and uncensored, let's run it (David Ondrej, random): p=0.68
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.73

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.19
- **Science News** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.36
- **Science News** · But what is cross-entropy? | Compression is Intelligence Part 2 (3Blue1Brown, existing): p=0.44
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.16
- **AI news** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): p=0.27
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.48
- **Politics and Economy News** · The world's most extreme places, explained (Johnny Harris, existing): p=0.40
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.10
- **Coding tutorials** · Compilation: 6 best FAANG system design mock interviews (ex-Google, Apple, Amazon, Meta engineers) (IGotAnOffer: Engineering, random): p=0.49

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.75** (1 wrong, 33 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 233 | 0 | 0 / 9 |
| 0.10 | 107 | 1 | 0 / 9 |
| 0.15 | 81 | 1 | 1 / 9 |
| 0.20 | 70 | 3 | 1 / 9 |
| 0.25 | 58 | 3 | 1 / 9 |
| 0.30 | 52 | 4 | 1 / 9 |
| 0.35 | 43 | 4 | 1 / 9 |
| 0.40 | 37 | 6 | 1 / 9 |
| 0.45 | 30 | 7 | 2 / 9 |
| 0.50 | 26 | 9 | 2 / 9 |
| 0.55 | 19 | 11 | 5 / 9 |
| 0.60 | 14 | 17 | 7 / 9 |
| 0.65 | 9 | 21 | 7 / 9 |
| 0.70 | 5 | 26 | 8 / 9 |
| 0.75 | 1 | 33 | 9 / 9 |
| 0.80 | 0 | 41 | 9 / 9 |
| 0.85 | 0 | 60 | 9 / 9 |
| 0.90 | 0 | 66 | 9 / 9 |
| 0.95 | 0 | 66 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 9 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

scaledown/classify-1: 58 calls, 361,104 input + 522 output tokens, $0.0144 charged
