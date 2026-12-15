# Categorization eval: 2026-12-15_1941_prompt-v2-batch_deepseek-v4.1-flash_openai_batch

model `deepseek-v4.1-flash` on an OpenAI-compatible server, prompt v2-batch, max output scaled to the categories asked, one call per video (--batch), each category left without an answer asked alone

522 of 540 calls done.
2 videos have no summary and weren't asked about: run `--summarize`.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 4 | 1 | 0 | 4/4 | 4/5 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 13 | 13 | 0 | 0 | 13/13 | 13/13 | 0 | yes |
| Science News | 9 | 9 | 0 | 1 | 9/10 | 9/9 | 0 | yes |
| AI news | 10 | 6 | 4 | 1 | 6/7 | 6/10 | 0 | yes |
| Tech | 4 | 2 | 2 | 0 | 2/2 | 2/4 | 0 | yes |
| Politics and Economy News | 4 | 4 | 0 | 1 | 4/5 | 4/4 | 0 | yes |
| Food for thought | 9 | 8 | 1 | 1 | 8/9 | 8/9 | 0 | yes |
| Coding tutorials | 5 | 5 | 0 | 2 | 5/7 | 5/5 | 0 | no |

## Wrong: said yes, labeled no

- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): The video is a physics explainer about the hypothetical effects of detonating a nuclear bomb at the bottom of the Mariana Trench.
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): It substantially covers using the AI coding tool Codex, AI prompting and tips for designing and building an app with AI.
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): The video's main subject is the current AI economic bubble, market collapse, and related government debt pressures.
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): The video reflects on culture, history, and society through topics such as Greenlandic identity, WWII bunkers, national preparedness, and abandoned communities.
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): The video teaches a software engineering workflow for planning large-scale work using maps, tickets, specs, and an issue tracker.
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): It presents and demonstrates a CLI developer tool for controlling browser tabs from the terminal, fitting the developer-tools/terminal category.

## Missed: said no, labeled yes

- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): The video covers three games involving a Slav Defense with h5 and related plans, not the Jobava London setup with d4, Nc3 and Bf4.
- **AI news** · The AI bubble is popping (David Ondrej, random): The video is commentary on the AI bubble, markets, and societal effects rather than AI tools and how people use them.
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): The video presents Wayfinder as a planning and issue-tracking tool and does not discuss AI models, AI coding tools, or AI workflows.
- **AI news** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): AI is mentioned as context for code testing, but the main subject is software testing rather than AI tools or workflows.
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): It discusses the academic theory and practical limitations of quantum AI rather than AI tools or how people use them.
- **Tech** · The AI bubble is popping (David Ondrej, random): The video focuses on the AI industry and investment bubble, not consumer technology or tech products.
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): Although it discusses an app and its revenue, the video is mainly a design/build process and AI how-to rather than consumer tech news or a product review.
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): It is a science and technology explainer, which the category explicitly excludes.

## Speed

On the 58 videos asked about every category: 3.5s and 580 output tokens per video on average (166.9 tokens/s here, input included), 58 calls in all.

## Tokens

deepseek-v4.1-flash: 58 calls, 98,620 input + 33,633 output tokens
