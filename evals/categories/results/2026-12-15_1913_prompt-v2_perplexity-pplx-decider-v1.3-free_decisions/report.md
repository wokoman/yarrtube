# Categorization eval: 2026-12-15_1913_prompt-v2_perplexity-pplx-decider-v1.3-free_decisions

model `perplexity/pplx-decider-v1.3:free` on OpenRouter Decisions (served as `perplexity/pplx-decider-v1.3-20261112`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 14 | 13/27 | 13/13 | 0 | no |
| Science News | 9 | 9 | 0 | 1 | 9/10 | 9/9 | 0 | yes |
| AI news | 10 | 7 | 3 | 3 | 7/10 | 7/10 | 0 | no |
| Tech | 4 | 3 | 1 | 29 | 3/32 | 3/4 | 0 | no |
| Politics and Economy News | 4 | 4 | 0 | 1 | 4/5 | 4/4 | 0 | yes |
| Food for thought | 9 | 8 | 1 | 3 | 8/11 | 8/9 | 0 | no |
| Coding tutorials | 5 | 5 | 0 | 25 | 5/30 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Chess gameplays** · iPhone Duo Review: First Generation Fun! (Marques Brownlee, random): p=0.54
- **Chess gameplays** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.51
- **Chess gameplays** · ALTMAN'S SINGULARITY is a LIE (Café Kyoto, random): p=0.50
- **Chess gameplays** · Contra el colapso: futuro más allá del fin (Alba Lafarga, random): p=0.55
- **Chess gameplays** · Macbook PROLED XDR Impressions: They Said They Wouldn't! (Marques Brownlee, random): p=0.50
- **Chess gameplays** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.51
- **Chess gameplays** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.52
- **Chess gameplays** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.50
- **Chess gameplays** · The oil apocalypse is here (Max Fisher, picked): p=0.55
- **Chess gameplays** · Un Telescopio Bajo el Hielo: El Nobel 2026 EXPLICADO (QuantumFracture, picked): p=0.61
- **Chess gameplays** · La época de ORO del ANARQUISMO ARGENTINO | LA FORA [EPISODIO 2] (Café Kyoto, existing): p=0.55
- **Chess gameplays** · Creé mi propio Claude Code (para aprender) (BettaTech, existing): p=0.64
- **Chess gameplays** · ¿Hay futuro en el capitalismo? (Alba Lafarga, existing): p=0.54
- **Chess gameplays** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.58
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.92
- **AI news** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.63
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.93
- **AI news** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.55
- **Tech** · Why They Can't Make World War 2 Feel This "Real" Anymore (Like Stories of Old, random): p=0.70
- **Tech** · 1 in a Billion Checkmate? | ChessMood Speedrun Ep 13 (Eric Rosen, random): p=0.61
- **Tech** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.53
- **Tech** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.54
- **Tech** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.66
- **Tech** · Contra el colapso: futuro más allá del fin (Alba Lafarga, random): p=0.68
- **Tech** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.62
- **Tech** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.72
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.90
- **Tech** · The Problem with Building One London (The B1M, random): p=0.62
- **Tech** · Sir, Can I Have a Jobava London With Extra Tactics? (IM Alex Banzea, picked): p=0.68
- **Tech** · This Opening is a Glitch in the Chess Matrix (IM Alex Banzea, picked): p=0.54
- **Tech** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.50
- **Tech** · Crushing Through the Kingside | Jobava London | GM Naroditsky’s Theory Speed Run (Daniel Naroditsky, picked): p=0.69
- **Tech** · Want To Crush The London System? (GothamChess, picked): p=0.51
- **Tech** · Getting Squeezed in the Philidor Defense (John Bartholomew, picked): p=0.53
- **Tech** · ALAPIN SICILIAN | No-Nonsense Beginner Guide (Volclus, picked): p=0.66
- **Tech** · Finding Powerful Squares!! | Rossolimo, Sicilian Defense | Top Theory Speedrun | GM Naroditsky (Daniel Naroditsky, picked): p=0.59
- **Tech** · Avoid This Opening Trap!! | Sicilian, Accelerated Dragon | GM Naroditsky’s Top Theory Speedrun (Daniel Naroditsky, picked): p=0.59
- **Tech** · Hyper accelereted dragon sicilian - Part 10 - One of my games (Jozarov’s chess channel, picked): p=0.61
- **Tech** · Rare & Venomous TRAP! | ChessMood Speedrun Ep 11 (Eric Rosen, picked): p=0.67
- **Tech** · US Election Results Are In (Felu Live, picked): p=0.81
- **Tech** · Will Israel’s election change anything? (Max Fisher, picked): p=0.82
- **Tech** · The oil apocalypse is here (Max Fisher, picked): p=0.60
- **Tech** · I Tried the Accelerated Dragon... Not What I Expected (IM Alex Banzea, existing): p=0.64
- **Tech** · La época de ORO del ANARQUISMO ARGENTINO | LA FORA [EPISODIO 2] (Café Kyoto, existing): p=0.69
- **Tech** · The world's most extreme places, explained (Johnny Harris, existing): p=0.72
- **Tech** · ¿Hay futuro en el capitalismo? (Alba Lafarga, existing): p=0.69
- **Tech** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.56
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): p=0.53
- **Food for thought** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.59
- **Food for thought** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.72
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.88
- **Coding tutorials** · Why They Can't Make World War 2 Feel This "Real" Anymore (Like Stories of Old, random): p=0.53
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.86
- **Coding tutorials** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.62
- **Coding tutorials** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.53
- **Coding tutorials** · Contra el colapso: futuro más allá del fin (Alba Lafarga, random): p=0.51
- **Coding tutorials** · Chess Tactics: Spot the Trigger, Not Just the Move (Dr. Can's Chess Clinic, random): p=0.68
- **Coding tutorials** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.58
- **Coding tutorials** · The Problem with Building One London (The B1M, random): p=0.52
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.79
- **Coding tutorials** · Sir, Can I Have a Jobava London With Extra Tactics? (IM Alex Banzea, picked): p=0.59
- **Coding tutorials** · This Opening is a Glitch in the Chess Matrix (IM Alex Banzea, picked): p=0.69
- **Coding tutorials** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.55
- **Coding tutorials** · Crushing Through the Kingside | Jobava London | GM Naroditsky’s Theory Speed Run (Daniel Naroditsky, picked): p=0.60
- **Coding tutorials** · Want To Crush The London System? (GothamChess, picked): p=0.60
- **Coding tutorials** · Getting Squeezed in the Philidor Defense (John Bartholomew, picked): p=0.61
- **Coding tutorials** · The Caro-Kann Is a Cheat Code Below 2000 (IM Alex Banzea, picked): p=0.55
- **Coding tutorials** · ALAPIN SICILIAN | No-Nonsense Beginner Guide (Volclus, picked): p=0.60
- **Coding tutorials** · Finding Powerful Squares!! | Rossolimo, Sicilian Defense | Top Theory Speedrun | GM Naroditsky (Daniel Naroditsky, picked): p=0.64
- **Coding tutorials** · Avoid This Opening Trap!! | Sicilian, Accelerated Dragon | GM Naroditsky’s Top Theory Speedrun (Daniel Naroditsky, picked): p=0.57
- **Coding tutorials** · Hyper accelereted dragon sicilian - Part 10 - One of my games (Jozarov’s chess channel, picked): p=0.61
- **Coding tutorials** · Rare & Venomous TRAP! | ChessMood Speedrun Ep 11 (Eric Rosen, picked): p=0.55
- **Coding tutorials** · I Tried the Accelerated Dragon... Not What I Expected (IM Alex Banzea, existing): p=0.59
- **Coding tutorials** · La época de ORO del ANARQUISMO ARGENTINO | LA FORA [EPISODIO 2] (Café Kyoto, existing): p=0.60
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.98
- **Coding tutorials** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.54

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.17
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.20
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.41
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.22
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.37
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.07

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.90** (4 wrong, 21 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 322 | 0 | 0 / 9 |
| 0.10 | 261 | 1 | 1 / 9 |
| 0.15 | 237 | 1 | 1 / 9 |
| 0.20 | 215 | 3 | 1 / 9 |
| 0.25 | 193 | 4 | 2 / 9 |
| 0.30 | 166 | 4 | 2 / 9 |
| 0.35 | 141 | 4 | 3 / 9 |
| 0.40 | 114 | 5 | 3 / 9 |
| 0.45 | 93 | 6 | 4 / 9 |
| 0.50 | 76 | 6 | 4 / 9 |
| 0.55 | 51 | 6 | 4 / 9 |
| 0.60 | 37 | 6 | 4 / 9 |
| 0.65 | 23 | 8 | 6 / 9 |
| 0.70 | 13 | 9 | 6 / 9 |
| 0.75 | 9 | 13 | 7 / 9 |
| 0.80 | 8 | 16 | 7 / 9 |
| 0.85 | 6 | 18 | 8 / 9 |
| 0.90 | 4 | 21 | 9 / 9 |
| 0.95 | 1 | 30 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 9 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

perplexity/pplx-decider-v1.3:free: 58 calls, 132,362 input + 522 output tokens, $0.0000 charged
