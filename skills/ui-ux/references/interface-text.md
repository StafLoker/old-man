# Interface text and What's New

The words people read in the application: titles, buttons, hints, errors, empty states, and the release notes. Where the words are stored and how the keys are named is `references/i18n.md`; this file is what to write.

There are two styles. A product keeps one, and the text already in it decides which.

| | **C-style** (classic) | **Y-style** (Yandex) |
| --- | --- | --- |
| **Voice** | Neutral and exact: says what is, what to do | Warm and playful: the product talks to the person |
| **For** | Tools, business software, anything used at work | Consumer products with a voice of their own |
| **Humour** | None | One light joke per text, about the feature or the trade |

C-style is the default: when the product has no voice yet, write C-style. Y-style costs more to write well and goes stale if it is forced.

## What both styles must say

The style changes the words, not what has to be said.

- **A button names what happens,** not "OK" or "Yes".
- **A confirmation asks a question,** says what is lost or replaced, and the accept button names the action.
- **An error says what happened and what to do.** A code alone is not a message.
- **A blocked action says why.**
- **An empty state says why it is empty and the next step.**
- **One term per concept** across the whole application.
- **Written once:** the text of an error several screens raise lives in the shared catalog.
- **Even in Y-style, forms, errors and confirmations are written C-style:** a person who is stuck needs the facts first. The personality goes to banners, headings, recap cards and the release notes, and the layout and components stay standard (the screens of Yandex Music are the usual tabs, lists and banners).

## C-style

**You, and plain words.** One form of address on every screen ("your local copy"). The words of the person's job, not of the code. What happens, not what the system is doing: "The server has a newer version than your local copy", not "Version conflict (409)". Short: a label is a noun, a button a verb, a hint one sentence.

| Text | Shape | Example |
| --- | --- | --- |
| **Title** | What it is, a noun | "Initial setup", "Server" |
| **Subtitle** | What it is for, or what to do | "Review the configuration before creating the flow" |
| **Button** | A verb | "Save", "Save and close", "Upload anyway" |
| **Field label** | A noun, above the field | "Executable path" |
| **Hint** | The effect or the default, one sentence | "Path to robotmonitor.exe. You can leave the default if you have not changed it." |
| **State** | One short word or phrase | "Draft", "Synced", "Pending upload", "Conflict" |
| **Empty state** | Why, then the next step | "No actions. Record a session to create them." |
| **Done screen** | A one-word title, then what the person can do now | "Ready" / "You can now create and run automation flows." |

**Confirmation.** The header is the question ("Download from the server?"). The message says what is lost: "Unsaved local changes will be lost and replaced by the server's version." The accept button names the action ("Upload anyway"). Cancel stays "Cancel".

**Errors.**

| Where | Shape | Example |
| --- | --- | --- |
| Next to a field | What is expected | "Enter a port between 1024 and 49151." |
| A failed operation | A title naming the operation, then the detail | "Error saving" + "The executable was not found at the given path. Check that the path is correct." |
| A code from outside | A sentence per code | exit code 6: "The environment is not the one of the recording (screen, scale, window or application)" |

A blocked action: "Cannot run: the flow has errors". A value is a parameter ("The executable does not exist: {path}"), and a plural is one message (`1 error | {count} errors`).

**What's New.** One line per change, a fact, for the people who use the software and not for developers:

- **A new thing says what the person can do now:** "You can now read articles from the web: copy the address and press Paste."
- **A fix says what was wrong and what works now:** "Fixed: on Android 12 and older, the player did not show in the notification shade. It is there now."
- **A change inside is one sentence about the benefit,** with no names of libraries, versions or advisories. This is the sentence the weekly security update of the kit adds, translated, once, under `## [Unreleased]`:

  > Improved app security and stability to provide you with a safer and more reliable experience.

## Y-style

The product is a character that talks to the person in a polite "вы", warm and never sarcastic. Read from the notes and screens of Yandex Music and Yandex Maps.

**In the interface the layout stays standard** and the personality goes to words that are not instructions:

| Text | Shape | Example |
| --- | --- | --- |
| **Banner headline** | A phrase about the person's own thing | «У вашей музыки есть цвет», «Это всё — музыка вашего года» |
| **A feature** | One word of its own, used everywhere: the note, the cards, the share button | «Распаковка» (the year recap), spelled with playful capitals on the cards |
| **A recap card** | Data turned into a sentence about the person, with a nudge | «40 раз слушали, но лайк так и не поставили. А трек-то, кажется, любимый. Может, пора?»; «Ваш грин флаг: Отличный вкус.» |
| **A wordplay** | Can carry the call to action | «Ваш жанр в 2026-м — рок, где песни слушают как стихи — до последнего слова. Наше последнее слово — подарок…» |
| **An action** | The usual verb | «Поделиться» |

**What's New.** A short paragraph, not a list: a hook, the benefit, a signature.

- **Even a maintenance version gets a line, in the vocabulary of the product.** Yandex Music says the bugs are gone through the sound engineer's trade: «Свели обновление: баги убрали в ноль, стабильность вывели повыше, а музыку оставили на первом плане» ("We mixed the update: bugs down to zero, stability up, the music kept in front"). The fix is still stated: the person learns what is better.
- **A hook, then the benefit.** A question with a wry answer («Вы слышали? Конечно, слышали — весь год»), a season («Лето заканчивается, но по-настоящему никуда не уходит»), a situation («Когда в городе сбоит GPS, выручит Яндекс Маяк»).
- **A signature closes the note:** a short wish that ends in a comma and plays on the topic or the season, then the team. «Ещё в шлёпанцах, но уже за работой, / команда Яндекс Музыки»; «фейдеры не трогать, / команда Яндекс Музыки».
- **The jokes are about the feature and the trade,** never about the team's mistakes. One joke per note. Seasons and the year are material: the note is read once and the date is part of the joke.
- **Every version has its own section.** Yandex Maps repeats one campaign line over several versions; the kit does not, because the release workflow reads the section of the version and fails if it is missing.
- **A security update keeps the voice of the product** but still says that security and stability improved. A joke that hides it is not allowed.

Examples in this voice, written here and not taken from Yandex, for a reader app:

> Теперь «Прочитай!» читает и статьи из интернета: вставьте ссылку, откиньтесь на спинку — и слушайте. Приятного прослушивания!

> Починили шторку на Android 12: пауза снова под рукой, как на хорошем магнитофоне. Слушайте без пауз,
> команда «Прочитай!»

## What's New, for both

`WHATS_NEW.md` is read in a store or on the first screen after an update. It says what changed for the person, not how it was done: the log for developers is `CHANGELOG.md`, and the two are not repeated.

- **The language of the product and the voice of the other entries of the file.** A store may limit the length: keep each entry short enough for the whole version to fit.
- **No internal words:** not "dependencies", "refactor", "migration", "endpoint", "service", "cache".
- **The heading of a section is the bare version:** no brackets, no date.
- **Plain text:** bullets with `- ` only, no bold, code spans, links or tables.
- **The net change since the last release,** as in the changelog: a feature added and reworked inside the version is one line in its final form, a reverted change does not appear, and earlier version numbers are not named.
- **Short:** about 6 lines at most in the C-style; join small changes in one.
- **The first version** says it is the first, then one line per main capability.
- **Every version has a section,** even one with no change a person would notice: it gets the benefit sentence of its style.
