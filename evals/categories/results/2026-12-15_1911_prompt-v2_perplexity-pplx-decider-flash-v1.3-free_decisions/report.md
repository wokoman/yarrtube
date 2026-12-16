# Categorization eval: 2026-12-15_1911_prompt-v2_perplexity-pplx-decider-flash-v1.3-free_decisions

model `perplexity/pplx-decider-flash-v1.3:free` on OpenRouter Decisions (served as `perplexity/pplx-decider-flash-v1.3-20261112`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 6 | 4/10 | 4/5 | 0 | no |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 12 | 1 | 1 | 12/13 | 12/13 | 0 | yes |
| Science News | 9 | 9 | 0 | 2 | 9/11 | 9/9 | 0 | no |
| AI news | 10 | 7 | 3 | 24 | 7/31 | 7/10 | 0 | no |
| Tech | 4 | 2 | 2 | 15 | 2/17 | 2/4 | 0 | no |
| Politics and Economy News | 4 | 4 | 0 | 7 | 4/11 | 4/4 | 0 | no |
| Food for thought | 9 | 6 | 3 | 2 | 6/8 | 6/9 | 0 | no |
| Coding tutorials | 5 | 5 | 0 | 13 | 5/18 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Jobava London** · 1 in a Billion Checkmate? | ChessMood Speedrun Ep 13 (Eric Rosen, random): p=0.85
- **Jobava London** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.76
- **Jobava London** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.58
- **Jobava London** · Avoid This Opening Trap!! | Sicilian, Accelerated Dragon | GM Naroditsky’s Top Theory Speedrun (Daniel Naroditsky, picked): p=0.57
- **Jobava London** · Hyper accelereted dragon sicilian - Part 10 - One of my games (Jozarov’s chess channel, picked): p=0.58
- **Jobava London** · I Tried the Accelerated Dragon... Not What I Expected (IM Alex Banzea, existing): p=0.61
- **Chess gameplays** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.54
- **Science News** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.79
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.93
- **AI news** · iPhone Duo Review: First Generation Fun! (Marques Brownlee, random): p=0.57
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.83
- **AI news** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.57
- **AI news** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.54
- **AI news** · Macbook PROLED XDR Impressions: They Said They Wouldn't! (Marques Brownlee, random): p=0.57
- **AI news** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.51
- **AI news** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.51
- **AI news** · The Problem with Building One London (The B1M, random): p=0.56
- **AI news** · Sir, Can I Have a Jobava London With Extra Tactics? (IM Alex Banzea, picked): p=0.58
- **AI news** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.60
- **AI news** · Crushing Through the Kingside | Jobava London | GM Naroditsky’s Theory Speed Run (Daniel Naroditsky, picked): p=0.62
- **AI news** · Want To Crush The London System? (GothamChess, picked): p=0.56
- **AI news** · The Caro-Kann Is a Cheat Code Below 2000 (IM Alex Banzea, picked): p=0.59
- **AI news** · ALAPIN SICILIAN | No-Nonsense Beginner Guide (Volclus, picked): p=0.59
- **AI news** · Finding Powerful Squares!! | Rossolimo, Sicilian Defense | Top Theory Speedrun | GM Naroditsky (Daniel Naroditsky, picked): p=0.61
- **AI news** · Avoid This Opening Trap!! | Sicilian, Accelerated Dragon | GM Naroditsky’s Top Theory Speedrun (Daniel Naroditsky, picked): p=0.61
- **AI news** · Hyper accelereted dragon sicilian - Part 10 - One of my games (Jozarov’s chess channel, picked): p=0.57
- **AI news** · Rare & Venomous TRAP! | ChessMood Speedrun Ep 11 (Eric Rosen, picked): p=0.51
- **AI news** · US Election Results Are In (Felu Live, picked): p=0.57
- **AI news** · Will Israel’s election change anything? (Max Fisher, picked): p=0.55
- **AI news** · The oil apocalypse is here (Max Fisher, picked): p=0.58
- **AI news** · I Tried the Accelerated Dragon... Not What I Expected (IM Alex Banzea, existing): p=0.57
- **AI news** · The world's most extreme places, explained (Johnny Harris, existing): p=0.58
- **AI news** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.67
- **Tech** · Why They Can't Make World War 2 Feel This "Real" Anymore (Like Stories of Old, random): p=0.54
- **Tech** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.64
- **Tech** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.51
- **Tech** · Contra el colapso: futuro más allá del fin (Alba Lafarga, random): p=0.62
- **Tech** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.71
- **Tech** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.60
- **Tech** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.63
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.91
- **Tech** · The Problem with Building One London (The B1M, random): p=0.63
- **Tech** · US Election Results Are In (Felu Live, picked): p=0.63
- **Tech** · Will Israel’s election change anything? (Max Fisher, picked): p=0.62
- **Tech** · The oil apocalypse is here (Max Fisher, picked): p=0.65
- **Tech** · La época de ORO del ANARQUISMO ARGENTINO | LA FORA [EPISODIO 2] (Café Kyoto, existing): p=0.55
- **Tech** · The world's most extreme places, explained (Johnny Harris, existing): p=0.57
- **Tech** · ¿Hay futuro en el capitalismo? (Alba Lafarga, existing): p=0.56
- **Politics and Economy News** · Chess Tactics: Spot the Trigger, Not Just the Move (Dr. Can's Chess Clinic, random): p=0.60
- **Politics and Economy News** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.56
- **Politics and Economy News** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.63
- **Politics and Economy News** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.62
- **Politics and Economy News** · Hyper accelereted dragon sicilian - Part 10 - One of my games (Jozarov’s chess channel, picked): p=0.60
- **Politics and Economy News** · I Tried the Accelerated Dragon... Not What I Expected (IM Alex Banzea, existing): p=0.66
- **Politics and Economy News** · ¿Hay futuro en el capitalismo? (Alba Lafarga, existing): p=0.52
- **Food for thought** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.59
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.81
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.67
- **Coding tutorials** · Chess Tactics: Spot the Trigger, Not Just the Move (Dr. Can's Chess Clinic, random): p=0.61
- **Coding tutorials** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.56
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.77
- **Coding tutorials** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.59
- **Coding tutorials** · Crushing Through the Kingside | Jobava London | GM Naroditsky’s Theory Speed Run (Daniel Naroditsky, picked): p=0.52
- **Coding tutorials** · Want To Crush The London System? (GothamChess, picked): p=0.61
- **Coding tutorials** · ALAPIN SICILIAN | No-Nonsense Beginner Guide (Volclus, picked): p=0.60
- **Coding tutorials** · Finding Powerful Squares!! | Rossolimo, Sicilian Defense | Top Theory Speedrun | GM Naroditsky (Daniel Naroditsky, picked): p=0.57
- **Coding tutorials** · Avoid This Opening Trap!! | Sicilian, Accelerated Dragon | GM Naroditsky’s Top Theory Speedrun (Daniel Naroditsky, picked): p=0.51
- **Coding tutorials** · Hyper accelereted dragon sicilian - Part 10 - One of my games (Jozarov’s chess channel, picked): p=0.68
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.92
- **Coding tutorials** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.61

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.48
- **Chess gameplays** · Want To Crush The London System? (GothamChess, picked): p=0.39
- **AI news** · The AI bubble is popping (David Ondrej, random): p=0.21
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.23
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.20
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.25
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.37
- **Food for thought** · ALTMAN'S SINGULARITY is a LIE (Café Kyoto, random): p=0.41
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.08
- **Food for thought** · You Will Only Like Half of This Video (Kurzgesagt – In a Nutshell, random): p=0.49

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.80** (6 wrong, 24 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 349 | 0 | 0 / 9 |
| 0.10 | 295 | 1 | 0 / 9 |
| 0.15 | 266 | 1 | 1 / 9 |
| 0.20 | 239 | 2 | 1 / 9 |
| 0.25 | 195 | 4 | 1 / 9 |
| 0.30 | 162 | 5 | 1 / 9 |
| 0.35 | 136 | 5 | 1 / 9 |
| 0.40 | 112 | 7 | 1 / 9 |
| 0.45 | 87 | 8 | 2 / 9 |
| 0.50 | 70 | 10 | 2 / 9 |
| 0.55 | 59 | 10 | 2 / 9 |
| 0.60 | 32 | 11 | 3 / 9 |
| 0.65 | 14 | 13 | 4 / 9 |
| 0.70 | 10 | 15 | 5 / 9 |
| 0.75 | 9 | 19 | 6 / 9 |
| 0.80 | 6 | 24 | 9 / 9 |
| 0.85 | 4 | 31 | 9 / 9 |
| 0.90 | 3 | 35 | 9 / 9 |
| 0.95 | 0 | 46 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 9 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

perplexity/pplx-decider-flash-v1.3:free: 58 calls, 132,362 input + 522 output tokens, $0.0000 charged
