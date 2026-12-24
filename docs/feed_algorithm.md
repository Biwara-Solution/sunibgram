# How the feed works

For people who change the feed. The page for students is `/about/algorithm`. The code is in `backend/infrastructure/repository/thread/`: `for_you.go` gathers the posts, `for_you_rank.go` puts them in order and holds every number. When a number changes there, change this file and that page too.

There is no AI model. For you is a formula. It never reads messages.

## 1. Which posts take part

Only posts of the last 7 days that the student may see. Archived posts, posts marked Not interested and posts already seen three times are left out.

| Source | At most |
|---|---|
| The student's own posts of the last 15 minutes | 5 |
| People they follow, up to 20 newest each | 300 |
| Their communities, up to 100 newest each | 200 |
| Liked in the last 3 days by people they follow | 100 |
| Popular on campus | 240 |
| Newest on campus | 120 |
| Newest of their faculty, 2 days | 120 |

The last three lists are the same for many students, so they are read once and kept for 15 seconds. Who may see a post is always checked for each student. A reply takes part only when it has a reaction. "Popular" adds up likes, 3 for a reply, 5 for a repost, 4 for a save and 2 for a share. A job does this every minute.

## 2. The score

For each post the formula guesses how likely each action is, multiplies it by what the action is worth, and adds everything up.

| Action | Worth |
|---|---|
| Reply | 8 |
| Repost or share | 5 |
| Follow the author | 5 |
| Save | 4 |
| Open the profile | 2 |
| Stay on the post | 2 |
| Like | 1 |
| Scroll past | -3 |
| Not interested | -8 |
| Report | -20 |

The guess goes up with:

- **Closeness**: how often the student replied to, reposted or liked this person. A reply counts 3, a repost 2, a like 1.
- **Interest**: what the student did before with the same hashtags and community. Staying 10 seconds counts for the topic, scrolling past counts a little against it.
- **Friends**: how many people they follow liked the post.
- **Place**: the same faculty counts fully, the same campus half.
- **Following** the author.
- **Reactions for each view**, evened out as long as few people have seen the post.

History goes back 12 weeks. Something from the last 15 minutes counts double, from the last month 1.25 times.

## 3. Age and what was seen

- A post has half of its score after 12 hours, a third after 24.
- Seen once leaves 35 percent of the score, seen twice 10 percent. After three times the post moves to the end of the feed.

## 4. The order

1. The student's own post of the last 15 minutes is on top.
2. Then the highest score.
3. After a post, the same person waits for three others, as long as there are others.
4. Place five is for a new voice: a post younger than 6 hours with fewer than 30 views.
5. A post and its repost count as one.

At most 500 posts are ranked. After them come all other posts, newest first, and at the very end the ones seen three times. So the feed does not stop for somebody who reads everything.

The order of one visit is kept for 30 minutes, so nothing moves or repeats while scrolling. Loading the feed again makes a new order. The same posts with the same reactions give the same order: nothing is shuffled. When very many students open the app in the same seconds, the server ranks 8 feeds at a time. Whoever would wait longer than a second gets the newest posts first for that visit.

## 5. A new student

Without history, follows or a faculty the formula still has the reactions of others, the age and the campus. So popular and new posts come first, and place five works the same.

## 6. Why a post is there

"Why you see this" in the menu of a post shows the first line that is true: they reply to the author often, it is in their community, they follow the author, people they follow liked it, it is from their faculty, it is popular on campus, or it is new.

## Other lists

- **Following**: the people they follow, newest first.
- **Own feeds and columns**: the topics and people that were chosen. No score.
- **Show new posts**: the app asks every 3 minutes how many posts came after the newest one it has. The button only shows when there are some.
