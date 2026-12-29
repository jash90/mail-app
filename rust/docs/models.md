# The model for summaries

**Qwen 3.5 2B, Q4_K_M, 1.28 GB, Apache 2.0.** Measured on 2026-12-29 with `mail-llm`'s program `bench`, the code that
runs in the app.

## How it was measured

- 63 fictional mails, each as subject and preview, which is all the current app gives to its model: the 35 threads of
  the demo mailbox, 26 mails that were written after the first round, one English mail and one that carries an order
  for the model.
- Four candidates, one after the other, each with the same prompts, seeds 11 and 22, temperature 0.2, top-p 0.9,
  top-k 20, at most 256 tokens.
- Two judges for every summary, who saw the mail and the summaries in random order without a word about models or
  prompts. Marks from 0 to 3 for language, facts and use. They agreed on 91 % and 93 % of the marks and were never more
  than one mark apart.
- "Good" means: at least 2.5 for facts and at least 2 for language and use, on average. "Wrong facts" means: 1 or less
  for facts, for example a question told as an answer.

## Result

The prompt of the app (`on_device_messages`), all 63 mails:

| Model | File | Licence | Good | 90 % interval | Wrong facts | Average of 9 |
|---|---|---|---|---|---|---|
| **Qwen 3.5 2B Q4_K_M** | 1281 MB | Apache 2.0 | **63 %** | 54–71 % | 15 % | 7.44 |
| Bielik 1.5B v3.0 Q8_0 | 1700 MB | Apache 2.0 | 55 % | 45–64 % | 25 % | 7.16 |
| LFM3 1.7B Q4_K_M | 1100 MB | LFM Open License | 51 % | 42–60 % | 13 % | 6.93 |
| Qwen 3.5 0.8B Q4_K_M | 533 MB | Apache 2.0 | 48 % | 39–56 % | 25 % | 6.61 |

The prompt of the current app, the same mails:

| Model | Good | Wrong facts | Average of 9 |
|---|---|---|---|
| **Qwen 3.5 2B** | **56 %** | 19 % | 6.95 |
| Bielik 1.5B | 43 % | 26 % | 6.42 |
| Qwen 3.5 0.8B | 37 % | 33 % | 5.97 |
| LFM3 1.7B | 25 % | 20 % | 4.74 |

- The smallest file would win if it were about as good. It is not: Qwen 2B writes a good summary 15 points more often
  (90 % interval 5 to 25), and 19 points with the current prompt (9 to 29). Asked whether a parking space is free, the
  small one answered "nie ma wolnego miejsca" or named a price of its own.
- Bielik writes the best Polish of the four (2.8 of 3) but invents more often (25 % against 15 %), and its file is the largest: only
  Q8_0 is official.
- LFM3 thinks aloud although its prompt closes the think block, so its thoughts end up in the summary. Its licence asks
  companies above 10 million dollars of yearly revenue for a contract.
- Between the first three the intervals overlap. Another set of mails could change their order, not the choice: the
  other two are larger or not under Apache 2.0.

## The prompt

The current app sends one English instruction to a large model in the cloud. The small models turned about one Polish
mail in ten into English with it, copied greetings and answered the mail. `on_device_messages` therefore names the
language, which the app finds out by itself, and shows one example. For Qwen 2B this raised "good" from 56 % to 63 %
and left no English summary of a Polish mail in this set. A short Polish mail without Polish letters can still
get one, because the app does not recognise it.

Tried and dropped, with Qwen 2B: examples as turns of the conversation (once the example itself came back as the
summary), a Polish and an English example together (English summaries of Polish mails), leaving out the sentence that is
cut off (without its signature a question was answered), and four other wordings without a clear gain.

## Speed and memory

On the GPU of an M1 Pro, middle values of 126 answers. The machine was busy with other work all the time (load average
300 to 600), so a quiet one is faster. Taken before the engine kept the instruction
between two mails, which saves about another fifth.

| Model | Load | First text | Whole summary | Characters a second | Memory, without the mapped file |
|---|---|---|---|---|---|
| **Qwen 3.5 2B** | 1.1–1.6 s | 0.4 s | 1.3 s | 121 | 0.2 GB |
| Qwen 3.5 0.8B | 0.7–1.0 s | 0.2 s | 0.6 s | 211 | 0.2 GB |
| LFM3 1.7B | 0.5–2.9 s | 0.4 s | 1.8 s | 172 | 0.2 GB |
| Bielik 1.5B | 0.2–1.2 s | 0.4 s | 1.3 s | 115 | 0.1 GB |

The mapped file comes on top: 1.3 GB for the chosen model. The smallest model on the device in the current app has a
file of 2.0 GB.

The chosen model in the app, nine summaries of the demo inbox, on the same busy Mac (load average 400 to 1000):

| Platform | Engine | Per summary | Memory |
|---|---|---|---|
| macOS | GPU | 0.4–1.9 s, the first after a start 2.3–4.9 s | 0.3 GB and the mapped file |
| iOS simulator | processor | 6 s | 1.4 GB |
| Android emulator | processor | 7 s at best, minutes when the Mac had no time for it | 1.4 GB, file included |
| Chrome, WebGPU | GPU | 2.4–2.7 s | 0.35 GB in the tab, 1.5 GB in the GPU process |
| Chrome, threads only | processor | 5.2–5.8 s | 1.6 GB |
| Linux in a container, emulated x86-64 | processor | about 25 s | 1.8 GB |

No real phone and no real PC was measured.

## What to expect

About one summary in seven has a wrong fact in it. Most come from a preview that ends in the middle of a sentence, or
from very short replies. The whole text of the mail in place of its preview would help more than a larger model; the
current app does not send it either.

## Measure again

The mails are in `model-mails.json`; the options are explained at the top of `crates/mail-llm/src/bin/bench.rs`.

```sh
cd rust
cargo run --release -p mail-llm --bin bench -- --model model.gguf --format qwen35 \
  --prompts prompts.json --seeds 11,22 --temperature 0.2 --top-p 0.9 --top-k 20 \
  --repeat-penalty 1.0 --max-tokens 256 --out result.json
```
