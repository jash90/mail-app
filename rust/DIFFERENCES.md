# Deliberate differences from the current app

What the Rust app does otherwise than the TypeScript app in `src/`, on purpose, with the reason. A difference that is
not listed here is a bug. What is simply not built yet stands in `docs/parity.csv`. Differences of single functions are
marked as `difference` in `golden/*.json`, next to the case that shows them.

## Reading mail

| Area | Current app | Rust app | Reason |
|---|---|---|---|
| Scripts, forms and frames in a mail | Scripts run, nothing is filtered | `ammonia` keeps layout markup, styles and pictures only; the web view has scripts off as well, and the page a policy that forbids the rest | A mail must not run code |
| Links in a mail | Open inside the box of the message and replace the mail | Open in the browser, mail or phone program of the system. Only `http`, `https`, `mailto` and `tel` leave the app | The current behaviour loses the mail, and any address could be opened |
| Links and pictures without a host (`#top`, `/login`) | Resolve against `about:blank` | Dropped; `//host/x` becomes `https://host/x` | They would lead into the app itself |
| Mail without HTML | An empty box, because the parser stores `''` and the fallback asks for `null` | Shows its text, escaped | Bug in the current app |
| One web view for each message | Each message has its own, with a script that reports its height | One web view for the thread; each mail stands in a shadow tree of its own | Heights need scripts, and many web views are slow. Rules of a mail for `html` and `body` do not match, because a shadow tree has neither |
| Very deep or bloated markup | Handed to the web view as it is | Deeper than 512 elements, or tags that grow more than tenfold: the text of the mail is shown | A mail of 74 KB could freeze the window and fill 196 MB |
| Web view too old for declarative shadow trees (Chrome and WebView before 111, Safari and iOS before 16.4) | – | The thread shows its text | The page would be empty |
| Windows without WebView2 | – | The thread shows its text | |
| Linux | – | The thread shows its text | A web view inside the window needs GTK there, which winit does not use |
| Reading place after the web process died | The message stays empty | The page is loaded again | |

## Window and list

| Area | Current app | Rust app | Reason |
|---|---|---|---|
| Wide window (840 pt and more) | The phone layout, stretched | The phone layout as a column on the left, the thread on its right | Decision of the owner, 2026-12-29 |
| Inbox view | Tiles by default; the list by day is part of "Needs you" | The list by day, without the cards | Decision of the owner for stage 1; the other views follow in stage 3 |
| Font | The font of the system | Inter, part of the app | egui needs the file of a font, and the platforms should look the same |
| Emoji in subjects | In colour | In colour on iOS and in the browser, in one colour elsewhere | egui cannot draw the emoji fonts of the other systems |
| Text size of the system | Every text follows it | Only the page of a mail on Android does | Known gap: the list relies on fixed heights |
| Arabic and Hebrew in lists and headers | Words in the right order | Words in the wrong order | Known gap: egui has no support for text from right to left |
| Read mark | Set when Gmail has answered | Set at once | Demo data has no server. Stage 2 decides again |
| Date formats | Every locale of the device | Polish, German, American and British English; ISO dates otherwise | There is no locale data in the app, and an ISO date cannot be misread |
| Rotation | Portrait only | Every orientation | The layout follows the width |
| Escape and the browser's Back | – | Close a dialog, then the thread | New platforms |

## Summaries

| Area | Current app | Rust app | Reason |
|---|---|---|---|
| Who writes them | The cloud by default; models on the device behind a build flag | A model on the device | Purpose of the rewrite. Cloud providers follow in stage 3 |
| Prompt | One English instruction, the model finds out the language | Another instruction with an example, and the app finds out the language (`on_device.rs`) | Small models follow it better, see `docs/models.md`. Known gap: a short Polish mail without Polish letters can get an English summary |
| Length | "max 500 characters" stands in the prompt only | The prompt asks for one or two sentences, and the app cuts at the end of a sentence within 500 characters | Small models do not count |
| Thinking of the model | Shown if the model writes it | Switched off, and removed if it appears | |
| Text of the mail that looks like a control token | Reaches the model as one | Broken up with a space | A mail could otherwise speak as the user |
| Stopped answers | Stored as finished for 24 hours | Dropped | Bug in the current app |
| Two summaries at once | Possible; the second fails with "Context is busy" | One after the other | |
| Order of the mails | By the importance of the sender, then by date | By date | The importance needs statistics, which come in stage 3 |
| Storage | 24 hours in the database | 24 hours in memory | The database comes in stage 2 |
| Starting again | Pull the list down | A button | egui has no gesture for it |
| Model card | In Settings | In the Summary tab | Settings come in stage 3 |
| Models | Three to choose from | One, chosen by measurement | |
| Deleting the model | Not the active one, with a message | The only one can be deleted, except while it writes | |
| Orders in a mail ("answer only with …") | Reach the cloud model | Reach the model as well, and it can obey them | Known limit: the text under a mail may be what its sender wants |
| Download | No way to stop it; checked by size only | Can be cancelled and goes on where it stopped; checked by size and SHA-256, from a fixed revision | |

## Platforms

| Area | Current app | Rust app | Reason |
|---|---|---|---|
| Application id | `com.jash.mail-app` on iOS, `com.jash.mailapp` on Android | `com.jash.mailapp.rust` | Both can be installed side by side until the old one goes |
| Android: end of the activity | The process stays | The process ends | winit cannot start a second event loop in one process |
| Mac while the model works | – | The app keeps itself out of App Nap and the Mac awake | With a covered window the work stopped |
| Phone while the model works | – | The screen stays on (Android) | Android cuts the network soon after the screen is off |
| Browser | – | The model lies in the private storage of the page. Without a usable GPU it writes on the processor. Escape is not heard while a mail has the keyboard: Tab leads out | |
| Tabs | Inbox, Summary, Stats, Settings | Inbox, Summary | The others have nothing to show before stage 3 |
| Demo mailbox | 33 threads | Two more: a newsletter with real HTML and a second mail of the courier | To show a table, pictures and a bundle |
