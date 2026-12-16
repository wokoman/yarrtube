# Categorization eval: 2026-12-15_1914_prompt-v2_upstage-solar-decide-flash_decisions

model `upstage/solar-decide-flash` on OpenRouter Decisions (served as `upstage/solar-decide-flash-20261008`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 3 | 13/16 | 13/13 | 0 | no |
| Science News | 9 | 9 | 0 | 2 | 9/11 | 9/9 | 0 | no |
| AI news | 10 | 6 | 4 | 0 | 6/6 | 6/10 | 0 | yes |
| Tech | 4 | 4 | 0 | 17 | 4/21 | 4/4 | 0 | no |
| Politics and Economy News | 4 | 4 | 0 | 3 | 4/7 | 4/4 | 0 | no |
| Food for thought | 9 | 7 | 2 | 1 | 7/8 | 7/9 | 0 | yes |
| Coding tutorials | 5 | 4 | 1 | 2 | 4/6 | 4/5 | 0 | no |

## Wrong: said yes, labeled no

- **Chess gameplays** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.60
- **Chess gameplays** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.62
- **Chess gameplays** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.51
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.97
- **Science News** · The oil apocalypse is here (Max Fisher, picked): p=0.56
- **Tech** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.60
- **Tech** · ALTMAN'S SINGULARITY is a LIE (Café Kyoto, random): p=0.67
- **Tech** · Compilation: 6 best FAANG system design mock interviews (ex-Google, Apple, Amazon, Meta engineers) (IGotAnOffer: Engineering, random): p=0.88
- **Tech** · kimi k3.1 changes everything... (David Ondrej, random): p=0.84
- **Tech** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.59
- **Tech** · This DeepSeek v4.1 is powerful and uncensored, let's run it (David Ondrej, random): p=0.86
- **Tech** · I tested 4 AI agents on 9 real tasks. Here’s who won. (How I AI, random): p=0.84
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.71
- **Tech** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.67
- **Tech** · Grok Bot is more useful than I thought (Brian Casel, random): p=0.70
- **Tech** · System design walkthrough: How to design a rate limiter, according to an ex-Apple EM (IGotAnOffer: Engineering, picked): p=0.73
- **Tech** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): p=0.71
- **Tech** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.70
- **Tech** · Creé mi propio Claude Code (para aprender) (BettaTech, existing): p=0.70
- **Tech** · I tested Claude Duet. Is it worth switching from Grok Bot? (How I AI, existing): p=0.78
- **Tech** · But what is cross-entropy? | Compression is Intelligence Part 2 (3Blue1Brown, existing): p=0.66
- **Tech** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.62
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): p=0.69
- **Politics and Economy News** · Contra el colapso: futuro más allá del fin (Alba Lafarga, random): p=0.55
- **Politics and Economy News** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.74
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.55
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.50
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.97

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.13
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.38
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.21
- **AI news** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): p=0.13
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.11
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.12
- **Food for thought** · You Will Only Like Half of This Video (Kurzgesagt – In a Nutshell, random): p=0.50
- **Coding tutorials** · Compilation: 6 best FAANG system design mock interviews (ex-Google, Apple, Amazon, Meta engineers) (IGotAnOffer: Engineering, random): p=0.21

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.90** (2 wrong, 23 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 243 | 0 | 0 / 9 |
| 0.10 | 105 | 0 | 0 / 9 |
| 0.15 | 77 | 4 | 1 / 9 |
| 0.20 | 62 | 4 | 2 / 9 |
| 0.25 | 57 | 6 | 2 / 9 |
| 0.30 | 53 | 6 | 2 / 9 |
| 0.35 | 49 | 6 | 2 / 9 |
| 0.40 | 38 | 7 | 3 / 9 |
| 0.45 | 32 | 7 | 3 / 9 |
| 0.50 | 28 | 8 | 4 / 9 |
| 0.55 | 24 | 9 | 5 / 9 |
| 0.60 | 21 | 9 | 7 / 9 |
| 0.65 | 18 | 10 | 7 / 9 |
| 0.70 | 13 | 12 | 8 / 9 |
| 0.75 | 7 | 12 | 8 / 9 |
| 0.80 | 6 | 13 | 8 / 9 |
| 0.85 | 4 | 18 | 8 / 9 |
| 0.90 | 2 | 23 | 9 / 9 |
| 0.95 | 2 | 35 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 9 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

upstage/solar-decide-flash: 58 calls, 413,757 input + 522 output tokens, $0.0207 charged
