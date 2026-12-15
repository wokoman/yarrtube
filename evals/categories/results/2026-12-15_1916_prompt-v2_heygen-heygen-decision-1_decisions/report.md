# Categorization eval: 2026-12-15_1916_prompt-v2_heygen-heygen-decision-1_decisions

model `heygen/heygen-decision-1` on OpenRouter Decisions (served as `heygen/heygen-decision-1-20261112`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 3 | 13/16 | 13/13 | 0 | no |
| Science News | 9 | 9 | 0 | 3 | 9/12 | 9/9 | 0 | no |
| AI news | 10 | 9 | 1 | 3 | 9/12 | 9/10 | 0 | no |
| Tech | 4 | 4 | 0 | 21 | 4/25 | 4/4 | 0 | no |
| Politics and Economy News | 4 | 4 | 0 | 4 | 4/8 | 4/4 | 0 | no |
| Food for thought | 9 | 8 | 1 | 5 | 8/13 | 8/9 | 0 | no |
| Coding tutorials | 5 | 5 | 0 | 22 | 5/27 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Chess gameplays** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.80
- **Chess gameplays** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.92
- **Chess gameplays** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.56
- **Science News** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.56
- **Science News** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.68
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.97
- **AI news** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.92
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.99
- **AI news** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.59
- **Tech** · Why They Can't Make World War 2 Feel This "Real" Anymore (Like Stories of Old, random): p=0.73
- **Tech** · 1 in a Billion Checkmate? | ChessMood Speedrun Ep 13 (Eric Rosen, random): p=0.50
- **Tech** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.85
- **Tech** · Contra el colapso: futuro más allá del fin (Alba Lafarga, random): p=0.89
- **Tech** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.50
- **Tech** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.65
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.80
- **Tech** · The Problem with Building One London (The B1M, random): p=0.78
- **Tech** · This Opening is a Glitch in the Chess Matrix (IM Alex Banzea, picked): p=0.71
- **Tech** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.65
- **Tech** · Avoid This Opening Trap!! | Sicilian, Accelerated Dragon | GM Naroditsky’s Top Theory Speedrun (Daniel Naroditsky, picked): p=0.68
- **Tech** · Hyper accelereted dragon sicilian - Part 10 - One of my games (Jozarov’s chess channel, picked): p=0.62
- **Tech** · Rare & Venomous TRAP! | ChessMood Speedrun Ep 11 (Eric Rosen, picked): p=0.65
- **Tech** · US Election Results Are In (Felu Live, picked): p=0.87
- **Tech** · Will Israel’s election change anything? (Max Fisher, picked): p=0.71
- **Tech** · The oil apocalypse is here (Max Fisher, picked): p=0.56
- **Tech** · I Tried the Accelerated Dragon... Not What I Expected (IM Alex Banzea, existing): p=0.50
- **Tech** · La época de ORO del ANARQUISMO ARGENTINO | LA FORA [EPISODIO 2] (Café Kyoto, existing): p=0.78
- **Tech** · The world's most extreme places, explained (Johnny Harris, existing): p=0.53
- **Tech** · ¿Hay futuro en el capitalismo? (Alba Lafarga, existing): p=0.73
- **Tech** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.50
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): p=0.93
- **Politics and Economy News** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.50
- **Politics and Economy News** · The Problem with Building One London (The B1M, random): p=0.50
- **Politics and Economy News** · ¿Hay futuro en el capitalismo? (Alba Lafarga, existing): p=0.62
- **Food for thought** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.53
- **Food for thought** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.68
- **Food for thought** · Will Israel’s election change anything? (Max Fisher, picked): p=0.80
- **Food for thought** · The oil apocalypse is here (Max Fisher, picked): p=0.65
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.91
- **Coding tutorials** · Why They Can't Make World War 2 Feel This "Real" Anymore (Like Stories of Old, random): p=0.65
- **Coding tutorials** · 1 in a Billion Checkmate? | ChessMood Speedrun Ep 13 (Eric Rosen, random): p=0.65
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.93
- **Coding tutorials** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.91
- **Coding tutorials** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.62
- **Coding tutorials** · Contra el colapso: futuro más allá del fin (Alba Lafarga, random): p=0.59
- **Coding tutorials** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.50
- **Coding tutorials** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.62
- **Coding tutorials** · Why Does -1/12 Keep Appearing Everywhere In Physics? (PBS Space Time, random): p=0.53
- **Coding tutorials** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.73
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.90
- **Coding tutorials** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.85
- **Coding tutorials** · Want To Crush The London System? (GothamChess, picked): p=0.56
- **Coding tutorials** · ALAPIN SICILIAN | No-Nonsense Beginner Guide (Volclus, picked): p=0.73
- **Coding tutorials** · Rare & Venomous TRAP! | ChessMood Speedrun Ep 11 (Eric Rosen, picked): p=0.68
- **Coding tutorials** · The oil apocalypse is here (Max Fisher, picked): p=0.56
- **Coding tutorials** · I Tried the Accelerated Dragon... Not What I Expected (IM Alex Banzea, existing): p=0.59
- **Coding tutorials** · La época de ORO del ANARQUISMO ARGENTINO | LA FORA [EPISODIO 2] (Café Kyoto, existing): p=0.71
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=1.00
- **Coding tutorials** · But what is cross-entropy? | Compression is Intelligence Part 2 (3Blue1Brown, existing): p=0.88
- **Coding tutorials** · The world's most extreme places, explained (Johnny Harris, existing): p=0.65
- **Coding tutorials** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.80

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.41
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.35
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.05

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.95** (3 wrong, 20 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 229 | 0 | 0 / 9 |
| 0.10 | 155 | 1 | 0 / 9 |
| 0.15 | 142 | 1 | 0 / 9 |
| 0.20 | 123 | 1 | 1 / 9 |
| 0.25 | 105 | 1 | 1 / 9 |
| 0.30 | 101 | 1 | 1 / 9 |
| 0.35 | 85 | 2 | 2 / 9 |
| 0.40 | 78 | 2 | 2 / 9 |
| 0.45 | 68 | 3 | 2 / 9 |
| 0.50 | 61 | 3 | 2 / 9 |
| 0.55 | 51 | 4 | 2 / 9 |
| 0.60 | 43 | 4 | 2 / 9 |
| 0.65 | 39 | 5 | 3 / 9 |
| 0.70 | 28 | 6 | 4 / 9 |
| 0.75 | 21 | 7 | 4 / 9 |
| 0.80 | 15 | 7 | 6 / 9 |
| 0.85 | 15 | 9 | 6 / 9 |
| 0.90 | 10 | 11 | 7 / 9 |
| 0.95 | 3 | 20 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 0 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

heygen/heygen-decision-1: 58 calls, 430,735 input + 0 output tokens, $0.0603 charged
