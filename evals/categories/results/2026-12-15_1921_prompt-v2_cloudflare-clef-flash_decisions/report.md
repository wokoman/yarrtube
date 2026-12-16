# Categorization eval: 2026-12-15_1921_prompt-v2_cloudflare-clef-flash_decisions

model `cloudflare/clef-flash` on OpenRouter Decisions (served as `cloudflare/clef-flash`), `noul` probability per category, belongs at >= 0.5, prompt v2, one call per video, one question per category

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 16 | 7/23 | 7/7 | 0 | no |
| Chess gameplays | 13 | 12 | 1 | 2 | 12/14 | 12/13 | 0 | no |
| Science News | 9 | 9 | 0 | 4 | 9/13 | 9/9 | 0 | no |
| AI news | 10 | 9 | 1 | 5 | 9/14 | 9/10 | 0 | no |
| Tech | 4 | 2 | 2 | 1 | 2/3 | 2/4 | 0 | yes |
| Politics and Economy News | 4 | 4 | 0 | 1 | 4/5 | 4/4 | 0 | yes |
| Food for thought | 9 | 7 | 2 | 4 | 7/11 | 7/9 | 0 | no |
| Coding tutorials | 5 | 5 | 0 | 3 | 5/8 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Sicilian** · iPhone Duo Review: First Generation Fun! (Marques Brownlee, random): p=0.67
- **Sicilian** · The AI bubble is popping (David Ondrej, random): p=0.57
- **Sicilian** · I Coached This Team Before the European Club Cup (ChessCoach Andras, random): p=0.51
- **Sicilian** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.56
- **Sicilian** · Compilation: 6 best FAANG system design mock interviews (ex-Google, Apple, Amazon, Meta engineers) (IGotAnOffer: Engineering, random): p=0.50
- **Sicilian** · Macbook PROLED XDR Impressions: They Said They Wouldn't! (Marques Brownlee, random): p=0.57
- **Sicilian** · kimi k3.1 changes everything... (David Ondrej, random): p=0.63
- **Sicilian** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.56
- **Sicilian** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.53
- **Sicilian** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.68
- **Sicilian** · I tested 4 AI agents on 9 real tasks. Here’s who won. (How I AI, random): p=0.57
- **Sicilian** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.54
- **Sicilian** · US Election Results Are In (Felu Live, picked): p=0.66
- **Sicilian** · Will Israel’s election change anything? (Max Fisher, picked): p=0.58
- **Sicilian** · I tested Claude Duet. Is it worth switching from Grok Bot? (How I AI, existing): p=0.64
- **Sicilian** · ¿Hay futuro en el capitalismo? (Alba Lafarga, existing): p=0.62
- **Chess gameplays** · iPhone Duo Review: First Generation Fun! (Marques Brownlee, random): p=0.54
- **Chess gameplays** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.56
- **Science News** · I tried Bryan Johnson's $2 MILLION anti-aging routine... on a $10 budget (Sara Klaus, random): p=0.62
- **Science News** · The absurd power of shared belief  | Lisa Feldman Barrett (Big Think, random): p=0.76
- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): p=0.88
- **Science News** · You Will Only Like Half of This Video (Kurzgesagt – In a Nutshell, random): p=0.59
- **AI news** · iPhone Duo Review: First Generation Fun! (Marques Brownlee, random): p=0.55
- **AI news** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): p=0.71
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.88
- **AI news** · Macbook PROLED XDR Impressions: They Said They Wouldn't! (Marques Brownlee, random): p=0.56
- **AI news** · A Clean Engine Report Can Hide a Lot of Learning (ChessCoach Andras, random): p=0.56
- **Tech** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.56
- **Politics and Economy News** · SpaceX shows off the ship for the Moon | CDM News 🚀 (CDM Extra, random): p=0.56
- **Food for thought** · US Election Results Are In (Felu Live, picked): p=0.52
- **Food for thought** · Will Israel’s election change anything? (Max Fisher, picked): p=0.64
- **Food for thought** · The oil apocalypse is here (Max Fisher, picked): p=0.54
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): p=0.54
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.63
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): p=0.84
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): p=0.89

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): p=0.32
- **Chess gameplays** · Finding Powerful Squares!! | Rossolimo, Sicilian Defense | Top Theory Speedrun | GM Naroditsky (Daniel Naroditsky, picked): p=0.49
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): p=0.35
- **Tech** · The AI bubble is popping (David Ondrej, random): p=0.46
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): p=0.43
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): p=0.11
- **Food for thought** · You Will Only Like Half of This Video (Kurzgesagt – In a Nutshell, random): p=0.39

## Thresholds

At 0.50: the scores above. Best by categories passing, then fewest wrong + missed: **0.85** (3 wrong, 30 missed, 9 of 9 categories pass).

| threshold | wrong | missed | categories passing |
|---|---|---|---|
| 0.05 | 456 | 0 | 0 / 9 |
| 0.10 | 439 | 0 | 0 / 9 |
| 0.15 | 421 | 1 | 0 / 9 |
| 0.20 | 370 | 1 | 0 / 9 |
| 0.25 | 273 | 1 | 0 / 9 |
| 0.30 | 193 | 1 | 0 / 9 |
| 0.35 | 142 | 2 | 0 / 9 |
| 0.40 | 100 | 4 | 0 / 9 |
| 0.45 | 63 | 5 | 1 / 9 |
| 0.50 | 36 | 7 | 3 / 9 |
| 0.55 | 28 | 9 | 5 / 9 |
| 0.60 | 15 | 15 | 5 / 9 |
| 0.65 | 9 | 17 | 5 / 9 |
| 0.70 | 6 | 19 | 6 / 9 |
| 0.75 | 5 | 20 | 7 / 9 |
| 0.80 | 4 | 22 | 8 / 9 |
| 0.85 | 3 | 30 | 9 / 9 |
| 0.90 | 0 | 38 | 9 / 9 |
| 0.95 | 0 | 59 | 9 / 9 |

## Speed

On the 58 videos asked about every category: 0.0s and 0 output tokens per video on average (0.0 tokens/s here, input included), 58 calls in all.

## Tokens

cloudflare/clef-flash: 58 calls, 156,490 input + 0 output tokens, $0.0057 charged
