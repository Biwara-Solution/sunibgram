# DESIGN.md

Rules for how Sunibgram looks and behaves. Read this before any change to a screen, a text or a scroll list.

- **Drawing of every screen and state:** https://claude.ai/artifact/FMfCQtyxnXb9zVzc7PNDuA (private). If this file and the drawing differ, ask the owner.
- **Behaviour reference:** Threads on the web. The Threads numbers below were measured on 24 December 2026 in a wide window (1707 px). Phone width was not measured.
- **Audience:** BINUS students, often on a phone, between classes, on campus Wi-Fi.
- **Dial:** ENERGY 1 / RHYTHM 2 / MOTION 1

## Never

1. No pill shapes. Only profile photos and the small icon on them are round. Buttons and fields have 8 px corners, boxes 12 px, the main column and windows 16 px.
2. No AI features, no Fox, no Premium, no plan or payment screens.
3. No fake counts, no invented "new posts" number, no red dot without something behind it.
4. No em dash, no emoji in the interface, no exclamation marks in messages.
5. No control that does nothing. Remove it until it works.
6. No Threads or Meta logo, name, text or photo.

## Look

Colours are CSS variables. Never write a colour in a component.

| Variable | Dark | Light | Use |
|---|---|---|---|
| `--bg` | `#101113` | `#ffffff` | Page |
| `--raise` | `#1a1c1f` | `#f4f5f7` | Menus, windows, fields |
| `--hover` | `#212428` | `#ebedf0` | Hover, current menu item, tags |
| `--line` | `#2a2d32` | `#e1e4e8` | Thin lines between posts |
| `--ctl` | `#737982` | `#7b828c` | Border of buttons and fields |
| `--text` | `#f3f4f6` | `#14161a` | Text, main button |
| `--sec` | `#aeb3bb` | `#4b515a` | Second text, action icons |
| `--ter` | `#959ba4` | `#5f656e` | Time, hints |
| `--link` | `#6ba6ff` | `#1f5fd0` | Links, focus ring |
| `--fill` | `#2f6fe0` | `#1f5fd0` | Unread count, own messages, switches |
| `--like` | `#ff6b7f` | `#c81e3c` | Liked heart only |
| `--danger` | `#ff7a7a` | `#b91c1c` | Block, report, delete, errors |

- **One accent.** Blue means a link, something unread, or yours. The main button is white on dark and black on light.
- **Type:** DM Sans. Post text is 15 px on 21 px lines. Column title 17 px. Weights 400, 500, 600.
- **Corners:** 2, 4, 8 or 12 px, and 6 px in Admin. Photos in posts 8 px.
- **Shadow:** only on menus, because they sit above the page.
- **Theme:** follows the device until the student picks light or dark. Both must work on every screen.
- **Admin** uses the Biwara Payment Gateway layout: top bar, and a left bar down to the bottom of the window.

## Frame

- **Computer:** left menu 252 px, one column of at most 620 px, right column 308 px.
- **Under 1160 px:** the right column goes away and must not load its data.
- **Under 1000 px:** the left menu shows icons only, without the feeds of the student. Feed tabs appear above the feed.
- **Under 640 px:** one column, top bar, and a bottom bar with Home, Messages, New post, Activity, Profile.
- **Left menu order:** For you, Search, Messages, Activity, Communities, Events, Profile. Under it "Your feeds": Following, My faculty, own feeds, Saved, Liked, Archive.
- Every row has an icon of 21 px, and all names start on one line. After five own feeds the rest sits behind "Show more".
- The menu button sits beside the logo: Appearance, Settings, Send feedback, Log out. **New post** stays at the bottom left, also when the list is longer than the screen.
- Rows are 36 px high for a mouse and at least 44 px for touch.
- The column title says where you are. No tabs above the feed on a computer.
- **Saved and Settings:** list on the left, content on the right. On a phone, one at a time.

## Post

Order: photo 36 px, name, faculty tag, community after a small arrow, time, menu at the right. Then text, then media, then actions.

- **Actions:** Like, Reply, Repost, Share, Save, in this order, all on the left. A zero is not shown. Large counts are short: 3.3K.
- **Reason lines** such as "You reply to dimas_k often" are not shown above posts. They are in the post menu under "Why you see this". Only Reposted, Pinned and the 24-hour clock sit above a post.
- **Long text** is cut after six lines with "Read all".
- **One photo:** keeps its shape, at most 430 px high. **Several:** a grid. Two stand side by side, three have the first one wide on top, four are two by two.

## Behaviour

| Action | What happens |
|---|---|
| Like, save, repost, follow | Changes at once. If the server refuses, it goes back and says so |
| Reply | Opens the post, with the reply field in the page and the cursor in it |
| Repost | Small menu: Repost, Quote. After reposting: Remove repost, Quote |
| Share | Window "Send to": people, search, Copy link |
| Post menu | Copy link / Not interested, Why you see this / Mute, Block, Report. The last two are red |
| Not interested, Mute, Block | The post folds into one line with Undo |
| Photo | Full screen on black, replies beside it. Escape or Back returns to the same place |
| Name | Underlines on hover. No card pops up |
| View activity | Window with likes, reposts, quotes and the people |
| Sort replies | Top or Recent, starts on Top |
| New post | The cursor is in the text. Post is off while empty or over 500 characters |
| Close a new post | Empty: closes. With text: "Save to drafts?" with Save, Don't save, Cancel |
| Activity filter | Opens from the word beside the title |
| Escape | Closes the top menu or window only |

- After a menu or window closes, focus goes back to the button that opened it.
- After a page change, focus goes to the page title.
- Clicking outside a menu closes it.

## Scrolling

This is the most important part of the app. Test it on a phone before you finish.

1. **Use the browser's own scroll.** No smooth scroll, snapping, or scroll code that moves the page.
2. **Load early.** Ask for the next page when 4 screens are left. If the student is still within 4 screens when it lands, ask again at once. Threads asks with about 4,000 px left.
3. **One request at a time.** A like, a save or a new render must not cancel or repeat it.
4. **Continue from the last post seen**, not from a page number. No post twice, none skipped.
5. **Keep about 20 posts in the page.** Take out posts far off screen and keep their space. Threads keeps 10 to 17.
6. **Nothing jumps.** The server sends width and height for every photo and video, and the space is there before the file. Goal: layout shift 0.
7. **Back means the same place.** Same feed, same order, same pixel, no new download.
8. **New posts wait.** Never push what someone is reading. Pressing For you goes to the top and shows them.
9. **Order is fixed for a visit.** For you is ranked once, then continues with older posts. Following is always newest first.
10. **Photos:** offer 320, 640, 1080 and full size, load the first one at once and the rest when near.
11. **Video:** no sound, plays only in view, one at a time, does not start by itself with reduced motion.
12. **Loading shapes** have the size of a real post and show after 200 ms. No spinner in the feed.
13. **A failed page stops** and shows "Couldn't load more posts" with "Try again". It never retries in a loop. An error never looks like an empty feed.
14. **No internet:** posts already loaded stay. One line says so.

**Goals:** 95 of 100 frames under 25 ms on a mid-range Android phone, 95 of 100 feed requests under 200 ms.

## Motion

- Hover, press and opacity changes only, at most 200 ms.
- Nothing slides, bounces or repeats. Respect `prefers-reduced-motion`.

## Every screen needs

- Loading, empty, failed, no internet and not allowed.
- Dark and light, 390 px, 820 px and 1440 px wide, without sideways scrolling.
- Keyboard use with a visible blue ring, a name on every button, a label on every field.
- Text contrast of at least 4.5 to 1, and 3 to 1 for borders of controls.

## Public pages

`/`, `/id` and everything under `/about` are for people without an account. They have their own look, on top of the colours and the type above.

- **Dial:** ENERGY 2 / RHYTHM 3 / MOTION 1
- **The app is the picture.** Every demo is the real app in a frame, played by a script with made-up people. No drawings, no stock photos, no AI pictures. Change the app, and the demos change with it.
- **One blue**, only at the top and the end of a page and in the menu. It moves slowly and follows the mouse. Text on it keeps 4.5 to 1 at the brightest spot.
- **Parts of the site are square, parts of the app are round.** So a visitor sees where the page ends and the app begins.
- **Three layouts:** phone up to 640 px, tablet up to 1160 px, computer. The menu fills a phone and is a panel of 400 px on a tablet.
- **Demos have no pause button**, by decision of the owner. With reduced motion the demos and the blue stand still.
- **No numbers about users** and no quotes until there are real ones. The numbers of the feed are the ones in `rank.rs`.
- **Two languages:** English at the short address, Indonesian with `/id` in front. A text changes in both.
- One campus logo, and the line that Sunibgram is not an official BINUS product.

## Sign-in pages

Log in, sign up and forgot password: a form in the look of the app. From 1000 px a picture stands beside it.

- **The picture is the one loud part:** students on a roof under a big cloud, in white dots and dark blue on our blue. It was made with an image tool, by decision of the owner. Nowhere else.
- One line of text on it, the same on every page. The cloud stays below the line. A phone and a tablet do not load the picture.
- One main button for each page, as wide as the form. With a second link in its row it stands on the right.
- "Send it again" is a link beside the label of the code, never a second button.
- A new password is typed once, with "Show" to check it.
- Sign up shows its steps above the title: a bar with a name for each, filled when someone reaches it, the name of the current one bold.
- Sunibgram is for every campus and starts with BINUS. Sign up asks for the university first, with its logo, and the email follows the choice. Elsewhere it is "your university email". "Campus" means a place, such as Kemanggisan.
- Short fields stand side by side, on a phone under each other.
- What fits in a field stands at the end of its label. So all fields are equally high, with the same space between them. Only a problem goes under a field.

## Messages and errors

One look for each case, so a student knows at once what kind of message it is.

| Case | Look | Part |
|---|---|---|
| Done | Short box at the bottom centre in the opposite colour, as wide as its text, no icon, 4 seconds | `toast` |
| An action failed | The same box with the warning icon, 6 seconds. "Try again" only when the same try can work later | `toastError` |
| A field is wrong | Red border and the reason under the field | `FieldProblem` |
| A form or window failed | Red bordered box with the warning icon, on its own line above the buttons. What was typed stays | `Problem` |
| A list or page failed | Warning icon, title, one button | `Empty` |
| More of a list failed | One line and "Try again" under the posts already there | `.list-note` |
| Before something is lost | Window with the question. The red button says what it does | `Ask` |
| No internet | One line at the bottom | `.offline-note` |

- An error is never only red: it always has words, and an icon when it stands alone.
- "Try again" is not for a refusal: the same answer would come back. It is also not for an action that switches something over, because the first try may have arrived.

## Words

- Say what happened in a few words. One action, only if it helps.
- No "Sorry", "Oops" or "Something went wrong". Never show server text.
- Examples: "Couldn't load posts. Try again", "Post deleted", "Blocked dimas_k. Undo", "No posts yet".
- Errors in a form sit under the field. A failed post stays in the feed with its text.
