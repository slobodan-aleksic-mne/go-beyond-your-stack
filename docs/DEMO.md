# Demo script

The finished video is [`Go-Beyond-Your-Stack-Demo-v2.mp4`](Go-Beyond-Your-Stack-Demo-v2.mp4) (2:59): a screen
recording of the running app with the real AI, with captions and a computer voice. Waiting times are cut, and
the first steps of the short Go goal were finished off camera. The steps below repeat the demo by hand, or
record it again: at most 3 minutes, screen recording only.

## Before recording

1. `docker compose up --build -d`, then open http://localhost:8080 and reload once without the cache
   (Cmd/Ctrl + Shift + R).
2. Browser at 1440 px, zoom 100 %, light theme, notifications off.
3. The header chip must say **AI online**. If it says "AI off", open it and switch the AI on.
4. Warm up the AI: on Progress, wait for the lesson and open **Common mistakes**. Both are then saved
   and appear at once. A new AI answer takes about 3–7 seconds; cut the wait.
5. Sign out, then open http://localhost:8080 again: it opens on the wizard. **Skip to demo profile**
   resets Ana every time, so any part can be recorded again.

## The video

| Time | Screen | What to do | What to say | Capability |
|---|---|---|---|---|
| 0:00–0:08 | Wizard | Show the first screen | Moving to a new stack without starting from zero; built in Rust | – |
| 0:08–0:30 | Wizard, Profile | Type a name, pick a home stack; then **Skip to demo profile**. Show Ana's skills, levels, jobs and goal | The profile stores skills, levels, experience and a goal: a role, a project or a new stack | 1 |
| 0:30–0:58 | Gap | Show the list of missing skills and the tree. **Add skill** → Redis → **Approve and save v3** | The gap comes from the skill graph. A change is previewed: finished work stays, then a new version is saved | 2, 4 |
| 0:58–1:12 | Gap, two tabs | The conflict (below) | Two tabs change the same path: the second gets a 409, and nothing is overwritten | 4 |
| 1:12–1:25 | Path | Timeline, steps with their reason, finish date | The path in learning order, with a study plan | 3 |
| 1:25–2:00 | Progress | Django next to Ecto, the AI lesson, **Common mistakes**. Tick the exercise, **Mark as done**, answer the quiz, save the level. Show what comes next | The AI explains the new skill through what Ana knows. The quiz is scored in Rust, not by the model | 4, 5 |
| 2:00–2:20 | AI off | Switch the AI off in the header chip | The note is now a labelled template, the quiz becomes a level picker, everything still works | 5 |
| 2:20–2:38 | Change goal | AI on. **Change goal** → Project: "A chat app for our support team with file uploads" → **Suggest a stack** → Elixir / Phoenix → **Review the impact** → **Approve and switch goal**. On Gap, approve a suggested skill | A project gets its own skills, each with a reason; the user decides | 1, 2, 5 |
| 2:38–2:50 | Finished goal | The last step of a short goal (below) | A finished goal joins the profile, and the next one can start | 4 |
| 2:50–3:00 | Extras | The bell with a missed day (below), dark mode, badges, a narrow window | One Rust crate, clean layers, tested | – |

### The 409 conflict

1. Sign in to the demo and open **Gap** in two tabs.
2. Tab A: **Add skill** → Redis. Leave the preview open.
3. Tab B: **Add skill** → GraphQL. Leave the preview open.
4. Tab A: **Approve and save v3**. It is saved.
5. Tab B: **Approve and save v3**. The message says "Your path changed meanwhile; reload it and try
   again", and the page shows the version from tab A.

In the video, tab A's approval is the one from 0:30–0:58, so open tab B's preview first.

### Finishing a goal

Record this as its own clip:

1. **Change goal** → New stack → **Go** (the language alone: 5 steps), approve, then **Generate learning path**.
2. Not recorded: on Progress, tick and finish the first four steps (**Decide later** skips the quiz).
3. Recorded: finish "Build a Go CLI". The page says "Go is complete"; Gap, Path and Progress leave the
   navigation; **Choose your next goal** starts the next one.
4. Profile → Experience → **Stacks learned** shows Go with its finish time.

### The bell: a missed study day

Record this as its own clip, about 5 seconds. If time is short, drop it first.

1. Open the demo with **Skip to demo profile**.
2. Run `scripts/demo-missed-day.sh`, then reload the page.
3. Open the bell: "You missed 1 study day", with the new finish date. **Recalculate** starts the plan
   again from today, and the notice goes away.

To say: the app works this out itself, without the AI. (From Friday to Sunday it says more than one day.)

### When the AI does not answer (not in the video)

With an AI server that accepts requests and never answers, each AI spot waits about 20 seconds (two
attempts of 10). The rest of the page stays usable meanwhile. Then the notes show the labelled template
with **Retry**, and the quiz becomes the level picker. `LLM_PROVIDER=failing` in `.env` and a restart
show the same fallbacks without the wait.
