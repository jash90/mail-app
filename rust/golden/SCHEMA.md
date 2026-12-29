# Golden data

What the TypeScript app answers, recorded so that the Rust port can be compared with it.

**Every value comes from the TypeScript code.** Never edit a JSON file here and never write a value down from Rust.
To change something, change the cases in `recorder/cases/` and record again, from the root of the repository:

```sh
bun rust/golden/record.mjs
cd rust && cargo test -p mail-golden
```

The recorder needs Bun and no `node_modules`. Recording twice gives the same bytes.

## Recordings

One file per module of the app: `source` names it, `functions` holds the cases of each exported function, one per line.

| Field of a case | Meaning |
|---|---|
| `name` | Unique within the function, together with `zone` and `locale` |
| `zone`, `locale`, `now` | The device the case ran on, only where the function reads them |
| `args` | The arguments by the names they have in the app. Dates are ISO texts, sets are lists, a missing argument was left out |
| `result` | What came back. `undefined` is `null`, a field that is `undefined` is left out, and text with half of a surrogate pair is `{"utf16": [..]}` |
| `throws` | In place of `result`: the name of the error |
| `difference` | Why the port answers something else on purpose. What it answers stands in the test |

`summarizeEmail` is recorded as the messages it sends to the model, `buildMailRows` with ids in place of threads. A body
of a batch that is nested deeper than 100 levels is recorded as `{"depth": ..}`, because no test could read it.

`crates/mail-golden/tests/replay` runs every case. A file or a function that no test replays fails a test, and so does a
`difference` that no longer is one.

## Demo mailbox

`demo/mailbox.json` is the fictional mailbox of `demo-source/` with two more threads from `recorder/extraThreads.mjs`: a
newsletter with the HTML of `extra/newsletter.html`, and a second mail of the courier on one day, which makes the only
bundle of the list.

| Field | Meaning |
|---|---|
| `now`, `zone` | The moment and the place that `internalDate` and the `Date` headers belong to |
| `user` | The signed-in user. `id` is the account id |
| `labels`, `threads` | As the Gmail API gives them, threads in the order of the fixtures |
| `sentAt` | For each message id: `daysAgo` and `at`, the local time `HH:MM` |

To move the mailbox to another moment, do what `threadTimestamps` in `demo-source/services/messageBuilder.ts` does.
Each message belongs to the local day `daysAgo` days before today at the time `at`. Then go through the thread from the
last message to the first: a message is at most two minutes before now, and at least three minutes before the next one.

`demo/threads.json`, `demo/messages.json` and `demo/rows.json` are recordings of the whole mailbox at its `now`. Their
`args` name threads and messages by id.
