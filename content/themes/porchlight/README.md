# Porchlight

A community theme for Vuuut's **Tools → Community**. A community is its people, so Porchlight's homepage shows them: members float in a constellation around the headline, with the newest post among them. Inside, the community is a calm three-column app: a rail, the conversation, and suggestions. On phones it becomes an app with a tab bar.

- **A homepage made of the community.** The hero is a night stage: live counts with an avatar stack, and the constellation of members around the newest post, with glass chips for the top group and the hottest tag. Below it are "Happening now" as a masonry of posts, groups with covers, what people are talking about (trending #tags set as one paragraph, sized by use), and people to know.
- **A footer that bookends the page.** It is a matching night panel. Visitors see the invitation to join with an avatar stack, then links, trending tags and the community's name as a large wordmark, fitted to the title by `porchlight.js`.
- **An app frame around every community page.** The feed, posts, members, profiles, groups, messages, notifications, joining and settings all sit in one frame. The rail has unread badges and your own card, or a join card for visitors. Vuuut's page sits in the centre and its suggestions on the right. On phones the rail becomes a bottom tab bar.
- **Vuuut's own parts, restyled.** Posts, the composer, likes (rose, with a heartbeat), comment bubbles, profiles with tinted covers, people and group cards, tabs, search, messages and forms all keep their markup and behaviour (community.js). Only the look changes.
- **Honest about privacy.** The homepage reads through `{{#get}}`, which returns nothing while the community is members-only. A closed community's homepage shows only the invitation.

Cobalt is for doing things, lime marks what's new and live, and rose is for likes. Headlines are set in Unbounded and everything people read and write in Onest; both fonts are bundled. Light and dark schemes.

## Templates

| Screen | Template |
|---|---|
| Every community page | `community/page.hbs` |
| Homepage | `home.hbs` (uses `{{#get "community_posts"}}`, `"community_members"`, `"community_groups"` and `"community_tags"`) |

`community/page.hbs` receives:

| Field | Contents |
|---|---|
| `active` | The current section: `feed`, `members`, `groups`, `messages`, `notifications`, `profile` |
| `heading` | The page's heading |
| `community` | `title`, `intro` and the URLs (`url`, `members_url`, `groups_url`, `new_group_url`, `messages_url`, `notifications_url`, `settings_url`, `join_url`), plus `guidelines_html` and `assets` |
| `me` | The signed-in member's profile, with `unread_notifications` and `unread_messages` |
| `signed_in`, `needs_profile`, `flash` | Who is visiting, and any message to show them |
| `parts.main`, `parts.side` | Vuuut's ready-made page and right column |
| `profile`, `is_me` | On a profile page only |
| `group` | On a group page only |

Include `{{{community.assets}}}`, and put the parts inside `<div class="vc pl-vc">`. Vuuut's community styles load after the theme, so overrides are written `.pl .vc-…`.

Gotcha: write `{{./excerpt}}`, `{{./comments}}` and `{{./cover}}`. Ghost helpers with those names otherwise win over the fields. `{{#get}}` renders its block even when the list is empty, so guard sections with `{{#if list}}`.

### `{{#get}}` resources

These return nothing unless the community is on and public.

- `community_posts`: posts from members in public groups (or no group), newest first; `order="popular"` puts the most-liked first. Each post has `excerpt`, `image`, `likes`, `comments`, `ago`, `url`, an `author` (a member) and an optional `group`.
- `community_members`: active members, most-followed first; `order="new"` puts the newest first. Each member has `name`, `handle`, `headline`, `avatar` or `initials` and `tint`, `followers`, `posts` and `url`.
- `community_groups`: listed groups, featured and biggest first. Private groups are listed, marked `private`, as on Vuuut's own groups page.
- `community_tags`: trending #tags from the last two weeks, with `tag`, `count` and `url`.

## Settings

| Setting | What it does |
|---|---|
| `community_address` | Where Tools → Social Networking lives (default `/network/`) |
| `hero_heading` / `hero_text` | The homepage's headline and line under it |
| `color_scheme`, `use_site_accent`, `show_journal` | Light, dark or automatic; cobalt or the site's accent; the team's posts on the homepage |

## Demo content

`demo/porchlight-demo.json` loads the Community sample: The Makers' Table, with ten members, four groups, posts with photos, comments, follows and likes. It also loads four journal posts, About and Code of conduct pages, and the menu. Install it from **Tools → Dummy content → Theme demo content**, or with `vuuut seed-theme-demo --theme porchlight`.
