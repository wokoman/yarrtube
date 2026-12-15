# Categorization eval: 2026-12-15_1912_prompt-v2_cloudflare-clef-2_decisions

model `cloudflare/clef-2` on OpenRouter Decisions (served as `cloudflare/clef-2-20261211`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 5 | 0 | 32 | 5/37 | 5/5 | 0 | no |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 2 | 13/15 | 13/13 | 0 | no |
| Science News | 9 | 9 | 0 | 2 | 9/11 | 9/9 | 0 | no |
| AI news | 10 | 9 | 1 | 3 | 9/12 | 9/10 | 0 | no |
| Tech | 4 | 2 | 2 | 3 | 2/5 | 2/4 | 0 | no |
| Politics and Economy News | 4 | 4 | 0 | 1 | 4/5 | 4/4 | 0 | yes |
| Food for thought | 9 | 8 | 1 | 2 | 8/10 | 8/9 | 0 | no |
| Coding tutorials | 5 | 5 | 0 | 5 | 5/10 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Jobava London** · iPhone Duo Review: First Generation Fun! (Marques Brownlee, random): p=0.58
- **Jobava London** · Why They Can't Make World War 2 Feel This "Real" Anymore (Like Stories of Old, random): p=0.59
- **Jobava London** · The AI bubble is popping (David Ondrej, random): p=0.56
- **Jobava London** · 1 in a Billion Checkmate? | ChessMood Speedrun Ep 13 (Eric Rosen, random): p=0.80
- **Jobava London** · ALTMAN'S SINGULARITY is a LIE (Café Kyoto, random): p=0.54
- **Jobava London** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.81
- **Jobava London** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.54
- **Jobava London** · Chess Tactics: Spot the Trigger, Not Just the Move (Dr. Can's Chess Clinic, random): p=0.79
- **Jobava London** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): p=0.53
- **Jobava London** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.83
- **Jobava London** · The TERRIFYING REAL story of the man who fell from space | Vladimir Komarov (Control de Misión, random): p=0.52
- **Jobava London** · Why Does -1/12 Keep Appearing Everywhere In Physics? (PBS Space Time, random): p=0.55
- **Jobava London** · You Will Only Like Half of This Video (Kurzgesagt – In a Nutshell, random): p=0.51
- **Jobava London** · This DeepSeek v4.1 is powerful and uncensored, let's run it (David Ondrej, random): p=0.51
- **Jobava London** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.54
- **Jobava London** · The Problem with Building One London (The B1M, random): p=0.54
- **Jobava London** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.51
- **Jobava London** · Want To Crush The London System? (GothamChess, picked): p=0.65
- **Jobava London** · Getting Squeezed in the Philidor Defense (John Bartholomew, picked): p=0.79
- **Jobava London** · The Caro-Kann Is a Cheat Code Below 2000 (IM Alex Banzea, picked): p=0.72
- **Jobava London** · ALAPIN SICILIAN | No-Nonsense Beginner Guide (Volclus, picked): p=0.69
- **Jobava London** · Finding Powerful Squares!! | Rossolimo, Sicilian Defense | Top Theory Speedrun | GM Naroditsky (Daniel Naroditsky, picked): p=0.80
- **Jobava London** · Avoid This Opening Trap!! | Sicilian, Accelerated Dragon | GM Naroditsky’s Top Theory Speedrun (Daniel Naroditsky, picked): p=0.87
- **Jobava London** · Hyper accelereted dragon sicilian - Part 10 - One of my games (Jozarov’s chess channel, picked): p=0.81
- **Jobava London** · The oil apocalypse is here (Max Fisher, picked): p=0.51
- **Jobava London** · Un Telescopio Bajo el Hielo: El Nobel 2026 EXPLICADO (QuantumFracture, picked): p=0.55
- **Jobava London** · System design walkthrough: How to design a rate limiter, according to an ex-Apple EM (IGotAnOffer: Engineering, picked): p=0.54
- **Jobava London** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): p=0.53
- **Jobava London** · I Tried the Accelerated Dragon... Not What I Expected (IM Alex Banzea, existing): p=0.75
- **Jobava London** · La época de ORO del ANARQUISMO ARGENTINO | LA FORA [EPISODIO 2] (Café Kyoto, existing): p=0.51
- **Jobava London** · ¿Hay futuro en el capitalismo? (Alba Lafarga, existing): p=0.60
- **Jobava London** · How to Deal With the e4 Knight in the Stonewall (ChessCoach Andras, existing): p=0.77
- **Chess gameplays** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.56
- **Chess gameplays** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.63
- **Science News** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.67
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.93
- **AI news** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.81
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.91
- **AI news** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.54
- **Tech** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.51
- **Tech** · The Ryan Gosling Movie That Became Every Guy's Personality (Like Stories of Old, random): p=0.56
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.55
- **Politics and Economy News** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.80
- **Food for thought** · The Problem with Building One London (The B1M, random): p=0.51
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.81
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.85
- **Coding tutorials** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.53
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.72
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.97
- **Coding tutorials** · But what is cross-entropy? | Compression is Intelligence Part 2 (3Blue1Brown, existing): p=0.68

## Missed: said no, labeled yes

- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.31
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.41
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.25
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.13

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.85** (4 wrong, 26 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 416 | 0 | 0 / 9 |
| 0.10 | 358 | 0 | 0 / 9 |
| 0.15 | 315 | 1 | 0 / 9 |
| 0.20 | 279 | 1 | 0 / 9 |
| 0.25 | 240 | 1 | 1 / 9 |
| 0.30 | 196 | 2 | 1 / 9 |
| 0.35 | 144 | 3 | 1 / 9 |
| 0.40 | 110 | 3 | 2 / 9 |
| 0.45 | 77 | 4 | 2 / 9 |
| 0.50 | 50 | 4 | 2 / 9 |
| 0.55 | 33 | 5 | 3 / 9 |
| 0.60 | 24 | 6 | 5 / 9 |
| 0.65 | 22 | 8 | 5 / 9 |
| 0.70 | 19 | 11 | 6 / 9 |
| 0.75 | 16 | 14 | 6 / 9 |
| 0.80 | 12 | 21 | 6 / 9 |
| 0.85 | 4 | 26 | 9 / 9 |
| 0.90 | 3 | 33 | 9 / 9 |
| 0.95 | 1 | 44 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 0 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

cloudflare/clef-2: 58 calls, 156,490 input + 0 output tokens, $0.0376 charged
