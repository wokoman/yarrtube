# Categorization eval: 2026-12-15_1937_prompt-v2-batch_deepseek-v4.1-flash_openai_batch_no-summary

model `deepseek-v4.1-flash` on an OpenAI-compatible server, prompt v2-batch, max output scaled to the categories asked, one call per video (--batch), each category left without an answer asked alone, no summary (title, chapters and the no-summary note)

540 of 540 calls done.

| category | labeled | found | missed | wrong | precision | recall | errors | pass |
|---|---|---|---|---|---|---|---|---|
| Jobava London | 6 | 3 | 3 | 0 | 3/3 | 3/6 | 0 | yes |
| Sicilian | 7 | 7 | 0 | 0 | 7/7 | 7/7 | 0 | yes |
| Chess gameplays | 14 | 14 | 0 | 0 | 14/14 | 14/14 | 0 | yes |
| Science News | 9 | 8 | 1 | 1 | 8/9 | 8/9 | 0 | yes |
| AI news | 10 | 6 | 4 | 2 | 6/8 | 6/10 | 0 | no |
| Tech | 4 | 3 | 1 | 0 | 3/3 | 3/4 | 0 | yes |
| Politics and Economy News | 4 | 4 | 0 | 1 | 4/5 | 4/4 | 0 | yes |
| Food for thought | 9 | 7 | 2 | 1 | 7/8 | 7/9 | 0 | yes |
| Coding tutorials | 5 | 4 | 1 | 3 | 4/7 | 4/5 | 0 | no |

## Wrong: said yes, labeled no

- **Science News** · What if you set off a nuke in the Mariana Trench? (xkcd's What If?, random): It is a science explainer exploring the physics and effects of a hypothetical nuclear explosion in the Mariana Trench.
- **AI news** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): OpenSpec is an AI coding/spec-driven workflow tool, and the video explains what it is and how it works.
- **AI news** · The Design Process Behind This $18K/Month App (Starter Story Build, random): The video substantially covers building an app with Codex, mastering AI prompts, and AI-assisted design/build workflows, making AI tool use a main subject.
- **Politics and Economy News** · The AI bubble is popping (David Ondrej, random): The AI bubble is presented as the main subject and is a current economic and industry development.
- **Food for thought** · The world's most extreme places, explained (Johnny Harris, existing): Segments on Greenlandic survival, Swiss bunkers, national preparedness, and a sealed ghost town offer long-form reflection on culture, history, and society.
- **Coding tutorials** · The Design Process Behind This $18K/Month App (Starter Story Build, random): A substantial part walks through building an app with Codex and AI prompting through to an MVP, functioning as an AI-assisted software-building tutorial.
- **Coding tutorials** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): It walks through a developer planning tool for issue trackers, tickets, specs and blocking relationships, which is software engineering workflow and tooling.
- **Coding tutorials** · De 20 minutos a 1 segundo: Controla tu navegador desde terminal (CodelyTV - Redescubre la programación, existing): It is a hands-on developer tutorial showing how to control a browser from the terminal, i.e. developer tools and walkthrough-style software engineering content.

## Missed: said no, labeled yes

- **Jobava London** · This Opening is a Glitch in the Chess Matrix (IM Alex Banzea, picked): The title does not name the opening and there is no summary or tags to confirm the Jobava London (d4, Nc3, Bf4) is what is played.
- **Jobava London** · Stop playing for traps! Do this to win more games (IM Alex Banzea, picked): The video is a chess games video with no indication that any game features the Jobava London setup (d4, Nc3, Bf4), so there isn't enough to tell.
- **Jobava London** · This rare opening is virtually unstoppable below 2000 elo (IM Alex Banzea, picked): The video is about an unnamed rare opening and three games; nothing identifies it as the Jobava London, so the details are insufficient.
- **Science News** · How I Survived Late-Stage Cancer (Kurzgesagt – In a Nutshell, random): The title suggests a personal cancer survival narrative, and without a summary it is not clear that this is a science or medicine news explainer.
- **AI news** · The AI bubble is popping (David Ondrej, random): It appears to be commentary on the AI industry and bubble rather than AI tools, models, workflows, or how people use them.
- **AI news** · /wayfinder: Nothing is too big to plan anymore (Matt Pocock, random): No AI tools or models are mentioned; the details only describe a planning/mapping tool and issue-tracker workflow, so AI is not the subject.
- **AI news** · How to Test Your Code (Even When AI Writes It) (ByteByteGo, picked): The video appears to focus on testing code, with AI mentioned only as the context in which code is written, not as the main subject.
- **AI news** · La Aparente Inutilidad de la IA Cuántica (QuantumFracture, existing): The topic appears to be quantum AI as a scientific idea rather than AI tools, workflows, or hands-on use, so it does not fit AI news.
- **Tech** · The Design Process Behind This $18K/Month App (Starter Story Build, random): It is an app design/build tutorial centered on AI tools, not consumer tech news, gadget reviews, or tech industry reporting.
- **Food for thought** · If you put a toaster in a freezer, which wins? (xkcd's What If?, random): The video is a science explainer, and the category excludes science and technology explainers.
- **Food for thought** · You Will Only Like Half of This Video (Kurzgesagt – In a Nutshell, random): The details are too vague to establish whether the video teaches or reflects on society or the human condition.
- **Coding tutorials** · What is OpenSpec and how does it work (CodelyTV - Redescubre la programación, random): It is an explainer about an AI coding workflow tool rather than a programming or software-engineering tutorial.

## Speed

On the 60 videos asked about every category: 4.0s and 753 output tokens per video on average (189.2 tokens/s here, input included), 60 calls in all.

## Tokens

deepseek-v4.1-flash: 60 calls, 97,130 input + 45,172 output tokens
