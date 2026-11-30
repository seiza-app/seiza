# UI clarity concepts

HTML concepts for making the app easier to read: what's clickable, what's a tab, and where each setting lives. They aren't part of the app, and nothing in the app changes until one is picked.

**To view them**, start the `prototypes` server in `.claude/launch.json` (port 4330), then open `http://127.0.0.1:4330/ui-clarity/`. The page shows the app as it is today (screenshots in `now/`) next to the three concepts at the real 400×600 window size, with one switch for Sky, Profiles and Settings. Every frame can be clicked through on its own.

- `a-two-inks.html`: the same layout, restyled. Clickable things are soft blue, and where you are is white with gold. The page nav is a segmented bar, and a profile's tabs are underlined.
- `b-rows-that-open.html`: short lists of rows that each open their own page with a way back, like Profiles › Writing › Sites › Reddit. Settings is grouped rows.
- `c-glance-tiles.html`: star chips pick the profile, and a grid of tiles shows its settings at a glance. The things you change most (a profile's name, star color and length ruler; the week's focus line and profile split) sit on the page, and the rest is in tiles that open a sheet with Done and help text. Its Your week page is `?screen=week`.
- `sky-starts.html`: three ways for C's Sky to start a session with any number of profiles (pick then start, start keys, a sideways shelf), with a 3 or 6 profiles switch. They're `c-glance-tiles.html?screen=sky&start=pick|keys|shelf&count=6`.
- `looks.html`: C in two looks side by side (`?look=rounded` or `?look=reticle`). Rounded uses familiar shapes. Reticle uses Seiza's own: lit corners on everything clickable, which close in on hover; quiet hairline reading panels with italic logbook headings; star glows for what's picked; a › for what opens, with ✦ kept for things in your sky; and star-chart drawers. **Reticle is the one picked.**
- `base.css` and `shared.js` hold the app's tokens, the frame with corner ticks, the shared content and the icons. The sky comes from `../ui-redesign/sky.js`.
