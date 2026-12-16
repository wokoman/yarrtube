# Categorization eval: 2026-12-15_1913_prompt-v2_antdigital-lingdt-decision-fast-1.0-free_decisions

model `antdigital/lingdt-decision-fast-1.0:free` on OpenRouter Decisions (served as `antdigital/lingdt-decision-fast-1.0-20261126`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 2 | 3 | 0 | 2/2 | 2/5 | 0 | yes |
| Sicilian | 7 | 4 | 3 | 0 | 4/4 | 4/7 | 0 | yes |
| Chess gameplays | 13 | 12 | 1 | 2 | 12/14 | 12/13 | 0 | no |
| Science News | 9 | 6 | 3 | 0 | 6/6 | 6/9 | 0 | yes |
| AI news | 10 | 5 | 5 | 0 | 5/5 | 5/10 | 0 | yes |
| Tech | 4 | 4 | 0 | 18 | 4/22 | 4/4 | 0 | no |
| Politics and Economy News | 4 | 3 | 1 | 0 | 3/3 | 3/4 | 0 | yes |
| Food for thought | 9 | 7 | 2 | 5 | 7/12 | 7/9 | 0 | no |
| Coding tutorials | 5 | 4 | 1 | 1 | 4/5 | 4/5 | 0 | yes |

## Wrong: said yes, labeled no

- **Chess gameplays** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.93
- **Chess gameplays** · ALAPIN SICILIAN | No-Nonsense Beginner Guide (Volclus, picked): p=0.92
- **Tech** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=1.00
- **Tech** · ALTMAN'S SINGULARITY is a LIE (Café Kyoto, random): p=1.00
- **Tech** · Compilation: 6 best FAANG system design mock interviews (ex-Google, Apple, Amazon, Meta engineers) (IGotAnOffer: Engineering, random): p=1.00
- **Tech** · kimi k3.1 changes everything... (David Ondrej, random): p=0.94
- **Tech** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.57
- **Tech** · You Will Only Like Half of This Video (Kurzgesagt – In a Nutshell, random): p=0.99
- **Tech** · This DeepSeek v4.1 is powerful and uncensored, let's run it (David Ondrej, random): p=1.00
- **Tech** · I tested 4 AI agents on 9 real tasks. Here’s who won. (How I AI, random): p=0.67
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.68
- **Tech** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=1.00
- **Tech** · Grok Bot is more useful than I thought (Brian Casel, random): p=1.00
- **Tech** · System design walkthrough: How to design a rate limiter, according to an ex-Apple EM (IGotAnOffer: Engineering, picked): p=1.00
- **Tech** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): p=1.00
- **Tech** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.99
- **Tech** · Creé mi propio Claude Code (para aprender) (BettaTech, existing): p=1.00
- **Tech** · I tested Claude Duet. Is it worth switching from Grok Bot? (How I AI, existing): p=0.88
- **Tech** · But what is cross-entropy? | Compression is Intelligence Part 2 (3Blue1Brown, existing): p=0.61
- **Tech** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.79
- **Food for thought** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.95
- **Food for thought** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.99
- **Food for thought** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.53
- **Food for thought** · Un Telescopio Bajo el Hielo: El Nobel 2026 EXPLICADO (QuantumFracture, picked): p=0.66
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.59
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.94

## Missed: said no, labeled yes

- **Jobava London** · This Opening is a Glitch in the Chess Matrix (IM Alex Banzea, picked): p=0.00
- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.00
- **Jobava London** · Rare & Venomous TRAP! | ChessMood Speedrun Ep 11 (Eric Rosen, picked): p=0.34
- **Sicilian** · 1 in a Billion Checkmate? | ChessMood Speedrun Ep 13 (Eric Rosen, random): p=0.01
- **Sicilian** · Rare & Venomous TRAP! | ChessMood Speedrun Ep 11 (Eric Rosen, picked): p=0.00
- **Sicilian** · I Tried the Accelerated Dragon... Not What I Expected (IM Alex Banzea, existing): p=0.06
- **Chess gameplays** · Finding Powerful Squares!! | Rossolimo, Sicilian Defense | Top Theory Speedrun | GM Naroditsky (Daniel Naroditsky, picked): p=0.08
- **Science News** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.03
- **Science News** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.28
- **Science News** · But what is cross-entropy? | Compression is Intelligence Part 2 (3Blue1Brown, existing): p=0.00
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.26
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.00
- **AI news** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): p=0.00
- **AI news** · Creé mi propio Claude Code (para aprender) (BettaTech, existing): p=0.13
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.03
- **Politics and Economy News** · The world's most extreme places, explained (Johnny Harris, existing): p=0.00
- **Food for thought** · Why They Can't Make World War 2 Feel This "Real" Anymore (Like Stories of Old, random): p=0.30
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.24
- **Coding tutorials** · Compilation: 6 best FAANG system design mock interviews (ex-Google, Apple, Amazon, Meta engineers) (IGotAnOffer: Engineering, random): p=0.21

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.95** (13 wrong, 22 missed, 7 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 44 | 10 | 3 / 9 |
| 0.10 | 38 | 12 | 3 / 9 |
| 0.15 | 34 | 13 | 5 / 9 |
| 0.20 | 33 | 13 | 6 / 9 |
| 0.25 | 32 | 15 | 6 / 9 |
| 0.30 | 30 | 17 | 6 / 9 |
| 0.35 | 30 | 19 | 6 / 9 |
| 0.40 | 28 | 19 | 6 / 9 |
| 0.45 | 26 | 19 | 6 / 9 |
| 0.50 | 26 | 19 | 6 / 9 |
| 0.55 | 25 | 19 | 6 / 9 |
| 0.60 | 23 | 19 | 6 / 9 |
| 0.65 | 22 | 19 | 6 / 9 |
| 0.70 | 19 | 19 | 6 / 9 |
| 0.75 | 19 | 19 | 6 / 9 |
| 0.80 | 18 | 19 | 6 / 9 |
| 0.85 | 18 | 20 | 6 / 9 |
| 0.90 | 17 | 21 | 6 / 9 |
| 0.95 | 13 | 22 | 7 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 0 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

antdigital/lingdt-decision-fast-1.0:free: 58 calls, 242,669 input + 0 output tokens, $0.0000 charged
