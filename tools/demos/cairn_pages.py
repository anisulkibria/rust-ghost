"""The sample documentation of Cairn: a made-up mapping API. `D` maps each
file name to its Markdown; the paragraphs are single lines on purpose."""
D = {}


def sec(n, slug, title, desc):
    D[f'docs/{n}0-{slug}/_index.md'] = f'---\ntitle: {title}\ndescription: {desc}\n---\n'


def page(sect, n, slug, title, summary, body, ago=20, keywords='', featured=False):
    D[f'docs/{sect}/{n}0-{slug}.md'] = f'---\ntitle: {title}\nsummary: {summary}\ndays_ago: {ago}\n' + (f'keywords: {keywords}\n' if keywords else '') + ('featured: true\n' if featured else '') + '---\n\n' + body.strip('\n') + '\n'


sec(1, 'getting-started', 'Getting started', 'From an empty folder to a map on the screen.')
S = '10-getting-started'
page(S, 1, 'quickstart', 'Quickstart', 'Put a map with a route on a page in about five minutes.', '''
You need a free account and a page that can load a script. No build tools are required.

1. Create a key

   Sign in, open **Settings → Keys** and choose **New key**. Copy the value that starts with `pk_`. This is a public key, so it may appear in the browser.

2. Install the library

   ```npm
   npm install @cairn/maps
   ```

   ```pnpm
   pnpm add @cairn/maps
   ```

   ```yarn
   yarn add @cairn/maps
   ```

3. Draw the map

   ```ts:src/map.ts{5-6}
   import { Map } from '@cairn/maps';

   const map = new Map('#map', {
     key: 'pk_live_3nK8',
     style: 'alpine',
     center: [7.65, 45.97],
     zoom: 12,
   });
   ```

4. Add a route

   ```ts:src/map.ts
   const route = await map.routes.plan({
     from: 'Zermatt',
     to: 'Hörnli Hut',
     mode: 'hike',
   });

   map.add(route);
   ```

> [!TIP]
> The map fills its container. If you see nothing, give the element a height first.

## What you have now

The page loads tiles for the visible area, plans a hiking route on the server and draws it as a line. Every request counts toward your [monthly limit](50-limits.md).

## Next steps

- [Learn how authentication works](20-authentication.md) before you put a key on a public page.
- [Choose or edit a style](../20-maps-and-styles/20-styles.md).
- [Keep a route off steep ground](../30-routes/20-steep-ground.md).
''', 3, 'install, setup, first map, begin', True)
page(S, 2, 'authentication', 'Authentication', 'Which key to use where, and how to replace one without downtime.', '''
Every request carries a key. There are two kinds, and the first letters tell them apart.

| Key | Starts with | Where it may be used |
| --- | --- | --- |
| Public | `pk_` | In a browser or an app. It can only read. |
| Secret | `sk_` | On your server only. It can read, write and spend. |

Send a secret key in the `Authorization` header:

```curl
curl https://api.cairn.example/v1/elevation?at=45.97,7.65 \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```

```js
const res = await fetch('https://api.cairn.example/v1/elevation?at=45.97,7.65', {
  headers: { Authorization: `Bearer ${process.env.CAIRN_SECRET}` },
});
```

```python
import os, requests

res = requests.get(
    "https://api.cairn.example/v1/elevation",
    params={"at": "45.97,7.65"},
    headers={"Authorization": f"Bearer {os.environ['CAIRN_SECRET']}"},
)
```

> [!DANGER]
> Never put a secret key in a page, an app or a public repository. Anyone who has it can use your account.

## Limit a public key

A public key works everywhere until you say where it may be used. Open the key and add the domains of your site, one per line. Requests from other domains then fail with `403`.

```text
example.com
*.example.com
localhost:3000
```

## Replace a key

1. Create the new key.
2. Deploy it to your servers.
3. Watch **Last used** on the old key until it stops changing.
4. Delete the old key.

Both keys work at the same time, so nothing breaks in between.

## Errors

| Status | Meaning |
| --- | --- |
| `401` | The key is missing or has been deleted. |
| `403` | The key exists but may not do this. |
''', 9, 'api key, token, secret, bearer', True)
page(S, 3, 'how-it-works', 'How Cairn works', 'Tiles, features and services: the three parts behind every map.', '''
A map on the screen is made of three things that load separately. Knowing which is which makes most problems easy to find.

## Tiles

The land, the water and the roads arrive as small square files. The library asks for the squares that are visible, plus one row around them. When a reader zooms in, it asks for smaller squares with more detail.

![The same place in four styles, from the greens of Alpine to the dark tones of Volcanic](/assets/images/styles.webp)

## Features

Markers, lines and areas are yours. They live in the browser and are drawn on top of the tiles. Changing one does not reload the map.

## Services

Routes, heights and places are questions that a server answers. Each has its own address and its own [limit](50-limits.md).

> [!NOTE]
> Tiles are cached for 30 days. Answers from services are never cached, because the ground they describe may change.

## Coordinates

Cairn writes longitude first, then latitude, in degrees: `[7.65, 45.97]`. This is the order of GeoJSON. Many other tools use the opposite order. If your marker lands in the sea near Somalia, swap the two numbers.
''', 24, 'architecture, concepts, tiles, geojson, coordinates')
page(S, 4, 'your-first-hiking-map', 'Build a hiking map', 'A longer tutorial: a trail, its height profile and a list of huts.', '''
In this tutorial you build a page that shows a trail, draws its profile and lists the huts along the way. It takes about half an hour.

## Set up the page

```html:index.html
<div id="map" style="height: 60vh"></div>
<canvas id="profile"></canvas>
<ul id="huts"></ul>
<script type="module" src="/src/main.ts"></script>
```

## Load the trail

Trails come as GPX files from most watches and apps. Cairn reads them directly.

```ts:src/main.ts
import { Map, readGpx } from '@cairn/maps';

const map = new Map('#map', { key: 'pk_live_3nK8', style: 'alpine' });
const trail = await readGpx('/trails/monte-rosa.gpx');

map.add(trail).fit({ padding: 40 });
```

## Draw the profile

Ask for heights along the line. Two hundred points are enough for a chart.

```ts:src/profile.ts{4}
export async function profile(map, trail) {
  const heights = await map.elevation.along(trail, {
    unit: 'm',
    points: 200,
  });

  return heights.map((h, i) => [i / 199, h]);
}
```

## Find the huts

```ts:src/huts.ts
const huts = await map.places.near(trail, {
  kind: 'alpine_hut',
  within: 500, // meters from the trail
});
```

<details>
<summary>Why 500 meters?</summary>

Huts are often a short detour away. With less than 300 meters you miss about one in four of them.

</details>

## Check your work

- [x] The map shows the whole trail
- [x] The profile starts and ends at the right height
- [ ] The list opens each hut on the map

The last one is yours to build. [Markers](../20-maps-and-styles/30-markers.md) shows how to react to a click.
''', 31, 'tutorial, gpx, trail, profile')
page(S, 5, 'limits', 'Limits', 'How many requests you can send, and what happens above that.', '''
Limits count per account, not per key.

| Setting | Free | Team | Business |
| --- | --- | --- | --- |
| Map views per month | 50,000 | 500,000 | Agreed with you |
| Routes per minute | 60 | 600 | 3,000 |
| Heights per request | 100 | 1,000 | 10,000 |
| Offline areas | 1 | 20 | No limit |

## Above the limit

Requests above a limit per minute fail with `429`. The header `Retry-After` says how many seconds to wait.

```http
HTTP/1.1 429 Too Many Requests
Retry-After: 12
Content-Type: application/json
```

The official libraries wait and try again on their own, up to three times.

> [!IMPORTANT]
> Map views above your monthly limit are not blocked. We write to you at 80% and at 100%, and ask you to change the plan if it happens two months in a row.

## Send fewer requests

- Ask for many heights in one request instead of one after the other.
- Plan a route when the reader stops dragging, not on every move.
- Reuse one map object when a page changes its content.
''', 12, 'rate limit, quota, 429, pricing')

sec(2, 'maps-and-styles', 'Maps and styles', 'Everything that a reader sees on the screen.')
S = '20-maps-and-styles'
page(S, 1, 'add-a-map', 'Add a map', 'Create a map, move it and remove it again.', '''
## Create

```ts
const map = new Map('#map', {
  key: 'pk_live_3nK8',
  center: [7.65, 45.97],
  zoom: 11,
});

await map.ready;
```

Wait for `map.ready` before you measure or move the map. Adding features earlier is fine: they are kept and drawn as soon as possible.

## Options

| Option | Type | Description |
| --- | --- | --- |
| `key` | string, required | A public key. |
| `center` | [lng, lat] | Where the map starts. Without it, the map shows everything you add. |
| `zoom` | number | From `0`, the whole world, to `18`, a single house. |
| `style` | string or object | The name of a [style](20-styles.md) or your own. |
| `controls` | boolean | Shows the buttons for zoom and compass. |
| `scroll` | boolean | Lets the wheel zoom. Turn it off for maps inside long pages. |

## Move

```ts
map.fly({ center: [6.86, 45.83], zoom: 13 });
map.fit(route, { padding: 48 });
```

`fly` follows a curve. Readers who asked their system for less motion get a short fade instead.

## Remove

```ts
map.remove();
```

Call it when a component disappears. It frees the memory of the graphics card, which matters in single-page apps.
''', 18, 'options, zoom, center, fit')
page(S, 2, 'styles', 'Styles', 'Four ready-made looks, and how to change one.', '''
A style decides which things are drawn and in which color. Pass its name when you create the map, or change it later.

```ts
map.setStyle('polar');
```

![Alpine, Desert, Polar and Volcanic side by side](/assets/images/styles.webp)

| Style | Best for |
| --- | --- |
| `alpine` | Hiking and outdoor sites. Shows contour lines from zoom 11. |
| `desert` | Warm, quiet backgrounds behind data. |
| `polar` | Winter sports and dense labels. |
| `volcanic` | Dark dashboards. |

## Change a style

Start from a ready-made style and override what you need.

```ts:src/style.ts
import { extend } from '@cairn/maps';

export const quiet = extend('alpine', {
  contours: { every: 50, color: '#b89b7c' },
  labels: { peaks: true, roads: false },
  water: '#dcecf2',
});
```

## Follow light and dark

```ts
const dark = matchMedia('(prefers-color-scheme: dark)');

map.setStyle(dark.matches ? 'volcanic' : 'alpine');
dark.addEventListener('change', (e) => {
  map.setStyle(e.matches ? 'volcanic' : 'alpine');
});
```

> [!WARNING]
> Changing the style removes layers that belong to the old one. Your own markers, lines and areas stay.
''', 5, 'theme, colors, dark mode, contour', True)
page(S, 3, 'markers', 'Markers', 'Mark a point, label it and react to a click.', '''
```ts
const hut = map.marker([7.74, 45.93], {
  label: 'Monte Rosa Hut',
  icon: 'hut',
});

hut.on('click', () => hut.open('<b>Monte Rosa Hut</b><br>2,883 m'));
```

## Options

| Option | Type | Description |
| --- | --- | --- |
| `label` | string | Shown beside the marker. Labels that would overlap are hidden. |
| `icon` | string | `pin`, `hut`, `peak`, `water`, `parking` or the address of an SVG file. |
| `priority` | number | Which label wins when two overlap. The higher number stays. |
| `draggable` | boolean | Lets the reader move the marker. |

## Many markers

Above a few hundred, use a layer. It draws everything at once and groups points that are close together.

```ts
map.layer('huts', {
  data: '/huts.geojson',
  cluster: { radius: 40 },
});
```

## Keyboard

Markers with a label can be reached with the Tab key and opened with Enter. A marker without a label is decoration, so screen readers skip it.
''', 27, 'pin, popup, click, cluster')
page(S, 4, 'labels', 'Languages and labels', 'Show names in the language of your readers.', '''
Names appear in the language of the page, taken from `<html lang>`. When a place has no name in that language, the local name is shown.

```ts
map.setLanguage('fr');
map.setLanguage(['rm', 'de']); // Romansh first, then German
```

## Names that people dispute

Some places have more than one name, and borders are not the same on every map. Cairn follows the country in the setting `view`.

```ts
new Map('#map', { key, view: 'CH' });
```

> [!NOTE]
> The setting changes labels and borders only. Routes and heights are the same everywhere.
''', 44, 'language, translation, names, borders')
page(S, 5, 'offline-areas', 'Offline areas', 'Save an area on the device for places without a signal.', '''
Offline areas work in the [apps for iOS and Android](../70-libraries/30-mobile.md) and in browsers that can store files.

```ts
const area = await map.offline.save({
  bounds: [[7.55, 45.88], [7.95, 46.08]],
  zoom: [8, 15],
  name: 'Monte Rosa',
});

area.on('progress', ({ done, total }) => console.log(done / total));
```

## How large is an area?

| Zoom | 10 × 10 km | 50 × 50 km |
| --- | --- | --- |
| up to 13 | 4 MB | 60 MB |
| up to 15 | 22 MB | 410 MB |

Every further zoom step takes about three times as much space.

## Keep it fresh

An area is updated in the background when the device is online and charging. After 60 days without an update, the map shows a small notice with the date of the data.
''', 39, 'offline, download, storage, cache')

sec(3, 'routes', 'Routes', 'Ways from one place to another, on foot, by bike or by car.')
S = '30-routes'
page(S, 1, 'plan-a-route', 'Plan a route', 'Ask for a way between two or more places.', '''
```ts
const route = await map.routes.plan({
  from: 'Zermatt',
  via: [[7.72, 45.98]],
  to: 'Gornergrat',
  mode: 'hike',
});

console.log(route.distance, route.duration, route.climb);
// 9840 (meters), 11700 (seconds), 1475 (meters)
```

![A hiking route that follows the slope and avoids the steepest side](/assets/images/route-light.webp#light)
![A hiking route that follows the slope and avoids the steepest side](/assets/images/route-dark.webp#dark)

## Modes

| Mode | Uses |
| --- | --- |
| `hike` | Paths and trails, with their difficulty |
| `walk` | Pavements and paths in towns |
| `bike` | Cycle paths first, then quiet roads |
| `drive` | Roads that are open to cars |

## Alternatives

Set `alternatives: 2` to get up to two more routes. They differ from the first by at least a third of their length.

## When there is no route

`plan` throws a `NoRouteError` when the places are not connected, for example by a glacier or a closed road. The error says how far it came:

```ts
try {
  await map.routes.plan(request);
} catch (error) {
  if (error.name === 'NoRouteError') show(error.reached);
  else throw error;
}
```
''', 7, 'directions, navigation, hike, bike', True)
page(S, 2, 'steep-ground', 'Avoid steep ground', 'Set the steepest slope that a route may cross.', '''
By default a hiking route may cross slopes of up to 35 degrees. Lower the number for families, winter or loose ground.

```ts
await map.routes.plan({
  from, to,
  mode: 'hike',
  slope: { max: 25, avoid: 18 },
});
```

| Field | Type | Description |
| --- | --- | --- |
| `max` | degrees | The route never crosses a steeper slope. |
| `avoid` | degrees | Steeper slopes are allowed, but the route goes a longer way round when it can. |

> [!DANGER]
> A route is a suggestion, not a promise that the ground is safe. Weather, snow and rockfall are not part of the data. Always say so next to a route.

## How slopes are measured

The slope comes from a height model with one point every five meters. Short cliffs and ledges can be missing. In Switzerland, Austria and Norway the grid is finer, with one point every two meters.
''', 16, 'slope, avalanche, safety, gradient')
page(S, 3, 'travel-time', 'Travel time areas', 'Show how far someone gets in a given time.', '''
```ts
const areas = await map.routes.reach({
  from: 'Chamonix',
  mode: 'walk',
  minutes: [15, 30, 60],
});

map.add(areas);
```

Each area is a polygon, the largest first, so that the smaller ones are drawn on top.

## Compare many places

To compare distances between many places, ask for a table. It is much faster than one route for each pair.

```ts
const table = await map.routes.table({
  from: huts,
  to: stations,
  mode: 'hike',
});

table.minutes[0][2]; // first hut to third station
```

A table may have up to 2,500 pairs.
''', 33, 'isochrone, matrix, reach, distance')
page(S, 4, 'export', 'Export a route', 'Give readers a file for their watch or phone.', '''
```ts
const gpx = route.toGpx({ name: 'Gornergrat' });
const json = route.toGeoJson();
```

| Format | Good for |
| --- | --- |
| GPX | Watches and most hiking apps |
| GeoJSON | Other maps and data tools |
| KML | Google Earth |

A GPX file contains the heights, so a watch can show the climb that is left.
''', 48, 'gpx, kml, download, garmin')

sec(4, 'elevation', 'Elevation', 'Heights for points, lines and whole areas.')
S = '40-elevation'
page(S, 1, 'heights', 'Heights for points', 'Ask how high one place is, or ten thousand.', '''
```curl
curl "https://api.cairn.example/v1/elevation?at=45.9763,7.6586" \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```

```js
const [height] = await cairn.elevation.at([[7.6586, 45.9763]]);
```

```python
height, = cairn.elevation.at([(7.6586, 45.9763)])
```

The answer is in meters above sea level: `4478`.

## Accuracy

| Area | Grid | Typical error |
| --- | --- | --- |
| Alps, Norway, New Zealand | 2 m | 0.5 m |
| Rest of Europe, North America | 5 m | 2 m |
| Everywhere else | 30 m | 8 m |

## Under water

For lakes, the height is that of the surface. For the sea, set `sea: "floor"` to get the depth as a negative number.
''', 14, 'height, altitude, dem')
page(S, 2, 'profiles', 'Profiles', 'The heights along a line, ready for a chart.', '''
```ts
const profile = await cairn.elevation.along(route, { points: 200 });

profile.heights; // [1608, 1612, 1619, …]
profile.climb;   // 1475
profile.steepest; // { slope: 31.4, at: 0.62 }
```

`at` is the place on the line, from `0` at the start to `1` at the end.

## Smoothing

A line that was recorded by a watch jumps by a few meters. Without smoothing, those jumps add up and the climb looks too large.

```diff
- cairn.elevation.along(recorded)
+ cairn.elevation.along(recorded, { smooth: 30 })
```

The number is a distance in meters. Thirty works well for hiking, ten for cycling.
''', 21, 'chart, climb, gpx, smoothing')
page(S, 3, 'contour-lines', 'Contour lines', 'Draw lines of equal height in the browser or get them as data.', '''
Contour lines appear on the map from zoom 11. The library draws them on the graphics card from the height tiles, so they stay sharp while the reader zooms.

```ts
map.setStyle(extend('alpine', {
  contours: { every: 20, bold: 100, labels: true },
}));
```

## As data

```curl
curl "https://api.cairn.example/v1/contours?bbox=7.6,45.9,7.8,46.0&every=50" \\
  -H "Authorization: Bearer $CAIRN_SECRET" -o contours.geojson
```

An area of 20 by 20 kilometers with a line every 50 meters is about 3 MB.
''', 42, 'isolines, topographic')

sec(5, 'places', 'Places', 'Find towns, peaks and addresses by name.')
S = '50-places'
page(S, 1, 'search', 'Search for a place', 'Turn words into places on the map.', '''
```ts
const places = await cairn.places.search('matterhorn', {
  near: [7.65, 45.97],
  kind: ['peak', 'town'],
  limit: 5,
});
```

```json:Answer
[
  {
    "id": "pl_7GkQ2",
    "name": "Matterhorn",
    "kind": "peak",
    "at": [7.6586, 45.9763],
    "country": "CH",
    "height": 4478
  }
]
```

Without `near`, well-known places come first. With it, close places come first.

## Kinds

`town`, `village`, `address`, `peak`, `pass`, `lake`, `alpine_hut`, `station` and `parking`.
''', 11, 'geocoding, address, find')
page(S, 2, 'autocomplete', 'Suggest while typing', 'A search box that answers after every letter.', '''
```ts
import { suggest } from '@cairn/maps/ui';

suggest('#search', {
  key: 'pk_live_3nK8',
  onPick: (place) => map.fly({ center: place.at, zoom: 13 }),
});
```

The box waits 120 milliseconds after the last key, sends one request and drops answers that arrive too late.

## Count as one search

All requests of one search count once if they share a session. The ready-made box does this for you. If you build your own, create a session when the reader starts typing:

```ts
const session = cairn.places.session();

input.addEventListener('input', () => session.suggest(input.value));
list.addEventListener('click', (e) => session.pick(e.target.dataset.id));
```
''', 29, 'autocomplete, typeahead, session')
page(S, 3, 'reverse', 'What is here?', 'Turn a point into a name.', '''
```ts
const place = await cairn.places.at([7.7491, 46.0207]);

place.name; // "Zermatt"
```

The answer is the smallest place that contains the point. In the mountains that is often a valley or a glacier instead of an address.

Set `kind: "address"` if you need a street. The answer is `null` when the nearest one is more than 300 meters away.
''', 52, 'reverse geocoding, coordinates to address')

sec(6, 'webhooks', 'Webhooks', 'Let Cairn tell your server when something happens.')
S = '60-webhooks'
page(S, 1, 'receive-events', 'Receive events', 'Set up an address that Cairn calls.', '''
1. Create a route on your server that accepts `POST` requests and answers with `200`.
2. Open **Settings → Webhooks** and add its address.
3. Choose the events you need.
4. Press **Send a test**.

```js:server.js
import express from 'express';

const app = express();

app.post('/cairn', express.raw({ type: 'application/json' }), (req, res) => {
  const event = JSON.parse(req.body);

  if (event.type === 'offline_area.ready') notify(event.data);

  res.sendStatus(200);
});
```

> [!IMPORTANT]
> Answer within five seconds. Do slow work afterwards, for example in a queue.

## When your server is down

Cairn tries again after 1 minute, 10 minutes, 1 hour and then every 6 hours for three days. The same event can arrive twice, so remember the value of `event.id`.
''', 19, 'callback, events, retry')
page(S, 2, 'verify-signatures', 'Verify signatures', 'Make sure that an event really comes from Cairn.', '''
Every request has a header `Cairn-Signature` with a time and a signature. Calculate the signature yourself and compare the two.

```js
import { verify } from '@cairn/node';

const event = verify(req.body, req.headers['cairn-signature'], process.env.WEBHOOK_SECRET);
```

```python
from cairn import verify

event = verify(request.data, request.headers["Cairn-Signature"], WEBHOOK_SECRET)
```

```go
event, err := cairn.Verify(body, r.Header.Get("Cairn-Signature"), secret)
if err != nil {
    http.Error(w, "bad signature", http.StatusBadRequest)
    return
}
```

Use the body exactly as it arrived. If a framework has already turned it into an object, the signature no longer fits.

## Without a library

The signature is an HMAC with SHA-256 over the time, a dot and the body.

```sh
printf '%s.%s' "$TIME" "$BODY" | openssl dgst -sha256 -hmac "$WEBHOOK_SECRET"
```
''', 19, 'hmac, security, sha256')
page(S, 3, 'event-types', 'Event types', 'Every event that Cairn sends.', '''
| Event | When | Data |
| --- | --- | --- |
| `offline_area.ready` | An area has been prepared for download. | The area |
| `offline_area.failed` | An area could not be prepared. | The area and a reason |
| `import.finished` | A file with your own places has been read. | How many were added |
| `limit.reached` | You have used 80% or 100% of a limit. | The limit |
| `key.used_from_new_domain` | A public key was used on a domain for the first time. | The key and the domain |

```json:An event
{
  "id": "ev_91Hs0",
  "type": "limit.reached",
  "created": "2026-11-24T09:12:44Z",
  "data": { "limit": "map_views", "used": 40000, "of": 50000 }
}
```
''', 35, 'webhook types, payload')

sec(7, 'libraries', 'Libraries', 'Official packages, and the command line.')
S = '70-libraries'
page(S, 1, 'javascript', 'JavaScript', 'One package for the browser, one for the server.', '''
| Package | Where |
| --- | --- |
| `@cairn/maps` | Browser. Draws maps and uses a public key. |
| `@cairn/node` | Server. Uses a secret key. |

```ts:server.ts
import { Cairn } from '@cairn/node';

const cairn = new Cairn(process.env.CAIRN_SECRET);
const route = await cairn.routes.plan({ from: 'Zermatt', to: 'Gornergrat', mode: 'hike' });
```

Both packages contain types. They run in Node 20, Bun and Deno, and in browsers from 2022 on.

## React

```tsx:Trail.tsx
import { Map, Marker } from '@cairn/react';

export function Trail({ huts }) {
  return (
    <Map style="alpine" fit={huts}>
      {huts.map((hut) => (
        <Marker key={hut.id} at={hut.at} label={hut.name} />
      ))}
    </Map>
  );
}
```
''', 8, 'node, react, typescript, sdk')
page(S, 2, 'python', 'Python', 'For servers, scripts and notebooks.', '''
```sh
pip install cairn-maps
```

```python
from cairn import Cairn

cairn = Cairn()  # reads CAIRN_SECRET

route = cairn.routes.plan("Zermatt", "Gornergrat", mode="hike")
print(f"{route.distance / 1000:.1f} km, {route.climb} m up")
```

## Many requests at once

```python
import asyncio
from cairn import AsyncCairn

async def main(points):
    async with AsyncCairn() as cairn:
        return await asyncio.gather(*(cairn.places.at(p) for p in points))
```

The client sends at most ten requests at a time and slows down when it gets close to a limit.
''', 26, 'pip, async, notebook')
page(S, 3, 'mobile', 'iOS and Android', 'Native maps with the same styles.', '''
```swift
import CairnMaps

let map = CairnMap(key: "pk_live_3nK8", style: .alpine)
map.center = Coordinate(7.65, 45.97)
view.addSubview(map)
```

```kotlin
val map = CairnMap(context, key = "pk_live_3nK8", style = Style.Alpine)
map.center = Coordinate(7.65, 45.97)
container.addView(map)
```

## Requirements

| Setting | iOS | Android |
| --- | --- | --- |
| Lowest version | 16 | 9 |
| Size in the app | 5.1 MB | 6.4 MB |
| Offline areas | Yes | Yes |

> [!TIP]
> Limit the public key to your bundle ID or package name, in the same place where you add domains.
''', 37, 'swift, kotlin, app, native')
page(S, 4, 'command-line', 'Command line', 'Plan, measure and export without writing code.', '''
```sh
# macOS and Linux
curl -fsSL https://get.cairn.example | sh

cairn login
```

## Examples

```sh
cairn route "Zermatt" "Gornergrat" --mode hike --gpx > gornergrat.gpx
cairn height 45.9763,7.6586
cairn area save "Monte Rosa" --bbox 7.55,45.88,7.95,46.08
```

| Flag | Works with | Description |
| --- | --- | --- |
| `--json` | every command | Prints the answer as JSON. |
| `--key` | every command | Uses this key instead of the saved one. |
| `--gpx` | `route` | Prints a GPX file. |
| `--quiet` | `area save` | Hides the progress. |
''', 30, 'cli, terminal, shell')

sec(8, 'api-reference', 'API reference', 'Every address, parameter and answer.')
S = '80-api-reference'
page(S, 1, 'introduction', 'Introduction', 'What all requests have in common.', '''
The API speaks JSON over HTTPS. All addresses start with the same base:

`GET https://api.cairn.example/v1/`

```curl
curl https://api.cairn.example/v1/status \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```

```json:Answer
{ "ok": true, "version": "2026-11-01" }
```

## Versions

The version is a date. Your account uses the version of the day you signed up, until you choose a newer one in **Settings → API**. Send the header `Cairn-Version` to try another version for a single request.

```http
GET /v1/status HTTP/1.1
Host: api.cairn.example
Cairn-Version: 2026-11-01
```

## Pages

Lists return up to 100 items. If there are more, the answer has a field `next`. Send it back as `after` to get the following page.

```json:Answer
{
  "items": [{ "id": "ar_2pQ", "name": "Monte Rosa" }],
  "next": "ar_2pQ"
}
```

## Repeat a request safely

Send your own `Idempotency-Key` with a `POST` request. If you repeat it with the same key within a day, you get the first answer again and nothing is done twice.

```curl
curl -X POST https://api.cairn.example/v1/areas \\
  -H "Authorization: Bearer $CAIRN_SECRET" \\
  -H "Idempotency-Key: 4f1c9a" \\
  -d name="Monte Rosa"
```
''', 6, 'rest, version, pagination, idempotency')
page(S, 2, 'routes-api', 'Routes', 'Plan a route and read it again.', '''
A route is a line with a distance, a duration and a climb. Routes are kept for 30 days.

## Plan a route

`POST /v1/routes`

| Parameter | Type | Description |
| --- | --- | --- |
| `from` | string or [lng, lat], required | Where the route starts. |
| `to` | string or [lng, lat], required | Where it ends. |
| `via` | array | Up to 23 places in between, in order. |
| `mode` | string | `hike`, `walk`, `bike` or `drive`. The default is `walk`. |
| `slope.max` | number | The steepest slope in degrees. Only for `hike`. |
| `alternatives` | number | From `0` to `2`. |

```curl
curl https://api.cairn.example/v1/routes \\
  -H "Authorization: Bearer $CAIRN_SECRET" \\
  -H "Content-Type: application/json" \\
  -d '{ "from": "Zermatt", "to": "Gornergrat", "mode": "hike" }'
```

```js
const route = await cairn.routes.plan({
  from: 'Zermatt',
  to: 'Gornergrat',
  mode: 'hike',
});
```

```python
route = cairn.routes.plan("Zermatt", "Gornergrat", mode="hike")
```

```go
route, err := client.Routes.Plan(ctx, cairn.RouteParams{
    From: "Zermatt",
    To:   "Gornergrat",
    Mode: cairn.Hike,
})
```

## The route object

| Field | Type | Description |
| --- | --- | --- |
| `id` | string | Starts with `rt_`. |
| `distance` | number | In meters. |
| `duration` | number | In seconds, without breaks. |
| `climb` | number | All meters upward, added together. |
| `steepest` | number | The steepest slope in degrees. |
| `line` | GeoJSON | The way itself. |
| `expires` | time | When the route is deleted. |

```json:Answer
{
  "id": "rt_5Zt81",
  "distance": 9840,
  "duration": 11700,
  "climb": 1475,
  "steepest": 31.4,
  "line": {
    "type": "LineString",
    "coordinates": [[7.7491, 46.0207], [7.7502, 46.0189]]
  },
  "expires": "2026-12-24T09:12:44Z"
}
```

## Read a route

`GET /v1/routes/{id}`

Returns the same object. After 30 days the answer is `404`.

```curl
curl https://api.cairn.example/v1/routes/rt_5Zt81 \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```

```js
const route = await cairn.routes.get('rt_5Zt81');
```

## Delete a route

`DELETE /v1/routes/{id}`

```curl
curl -X DELETE https://api.cairn.example/v1/routes/rt_5Zt81 \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```

```js
await cairn.routes.delete('rt_5Zt81');
```
''', 4, 'endpoint, post, route object')
page(S, 3, 'elevation-api', 'Elevation', 'Heights and profiles.', '''
## Get heights

`GET /v1/elevation`

| Parameter | Type | Description |
| --- | --- | --- |
| `at` | string, required | Points as `lat,lng`, separated by `;`. |
| `unit` | string | `m` or `ft`. The default is `m`. |
| `sea` | string | `surface` or `floor`. The default is `surface`. |

```curl
curl "https://api.cairn.example/v1/elevation?at=45.9763,7.6586;45.9369,7.8668" \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```

```js
await cairn.elevation.at([[7.6586, 45.9763], [7.8668, 45.9369]]);
```

```json:Answer
{ "unit": "m", "heights": [4478, 4634] }
```

## Get a profile

`POST /v1/elevation/profile`

| Parameter | Type | Description |
| --- | --- | --- |
| `line` | GeoJSON, required | A line with up to 10,000 points. |
| `points` | number | How many heights to return, from `2` to `2000`. |
| `smooth` | number | A distance in meters. |

```curl
curl https://api.cairn.example/v1/elevation/profile \\
  -H "Authorization: Bearer $CAIRN_SECRET" \\
  -d @trail.geojson
```

```js
await cairn.elevation.along(line, { points: 200, smooth: 30 });
```
''', 14, 'height endpoint, profile endpoint')
page(S, 4, 'places-api', 'Places', 'Search, suggest and look up.', '''
## Search

`GET /v1/places`

| Parameter | Type | Description |
| --- | --- | --- |
| `q` | string, required | What the reader typed. |
| `near` | string | A point as `lat,lng`. Close places come first. |
| `kind` | string | One or more kinds, separated by commas. |
| `lang` | string | The language of the names, such as `fr`. |
| `limit` | number | From `1` to `20`. The default is `5`. |

```curl
curl "https://api.cairn.example/v1/places?q=matterhorn&kind=peak" \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```

```js
await cairn.places.search('matterhorn', { kind: ['peak'] });
```

```python
cairn.places.search("matterhorn", kind=["peak"])
```

## Look up a point

`GET /v1/places/at`

| Parameter | Type | Description |
| --- | --- | --- |
| `point` | string, required | As `lat,lng`. |
| `kind` | string | Only answer with this kind. |

```curl
curl "https://api.cairn.example/v1/places/at?point=46.0207,7.7491" \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```

```json:Answer
{ "id": "pl_4Rwq1", "name": "Zermatt", "kind": "village", "country": "CH" }
```
''', 11, 'geocoding endpoint')
page(S, 5, 'areas-api', 'Offline areas', 'Prepare areas on the server for your apps.', '''
## Create an area

`POST /v1/areas`

| Parameter | Type | Description |
| --- | --- | --- |
| `name` | string, required | Shown to the reader. |
| `bbox` | array, required | West, south, east and north. |
| `zoom` | [min, max] | The default is `[8, 14]`. |
| `style` | string | The name of a style. |

```curl
curl https://api.cairn.example/v1/areas \\
  -H "Authorization: Bearer $CAIRN_SECRET" \\
  -H "Content-Type: application/json" \\
  -d '{ "name": "Monte Rosa", "bbox": [7.55, 45.88, 7.95, 46.08] }'
```

```js
await cairn.areas.create({ name: 'Monte Rosa', bbox: [7.55, 45.88, 7.95, 46.08] });
```

The area is ready when the event `offline_area.ready` arrives.

## List areas

`GET /v1/areas`

```curl
curl https://api.cairn.example/v1/areas \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```

```json:Answer
{
  "items": [
    { "id": "ar_2pQ", "name": "Monte Rosa", "status": "ready", "size": 23068672 }
  ],
  "next": null
}
```

## Delete an area

`DELETE /v1/areas/{id}`

Devices that have already saved the area keep it, but it is no longer updated.

```curl
curl -X DELETE https://api.cairn.example/v1/areas/ar_2pQ \\
  -H "Authorization: Bearer $CAIRN_SECRET"
```
''', 39, 'area endpoint, download')
page(S, 6, 'errors', 'Errors', 'What each status means and what to do.', '''
Every error has the same shape. Show `message` to a developer, not to your readers.

```json:An error
{
  "error": {
    "code": "slope_too_low",
    "message": "No route stays below 10 degrees. The flattest one reaches 22.",
    "field": "slope.max",
    "request": "rq_81Kx0"
  }
}
```

## Status codes

| Status | Code | What to do |
| --- | --- | --- |
| `400` | `invalid` | Correct the parameter in `field`. |
| `401` | `no_key` | Send a key. |
| `403` | `not_allowed` | Use a secret key, or allow this domain. |
| `404` | `not_found` | Check the ID. Routes disappear after 30 days. |
| `409` | `in_progress` | The same request is still running. Wait a moment. |
| `422` | `no_route` | The places are not connected in this mode. |
| `429` | `too_many` | Wait for the seconds in `Retry-After`. |
| `500` | `internal` | Try again. If it stays, send us the `request`. |

## Try again

Repeat `429` and `500` with a growing pause. Do not repeat the others: the answer will be the same.

```js
for (let wait = 500; ; wait *= 2) {
  const res = await fetch(url, options);
  if (res.status !== 429 && res.status < 500) break;
  if (wait > 8000) throw new Error('Cairn does not answer');
  await new Promise((ok) => setTimeout(ok, wait));
}
```
''', 13, 'status, 400, 401, 404, 500, retry')


def help_(sect, n, slug, title, summary, body, ago=30):
    D[f'helpdesk/{sect}/{n}0-{slug}.md'] = f'---\ntitle: "{title}"\nsummary: {summary}\ndays_ago: {ago}\n---\n\n' + body.strip('\n') + '\n'


for f, t, d in (('10-first-steps', 'First steps', 'Maps that do not show up, and other beginnings.'), ('20-account-and-billing', 'Account and billing', 'Plans, invoices and people.'), ('30-data', 'Data', 'Where the map comes from and how to correct it.')):
    D[f'helpdesk/{f}/_index.md'] = f'---\ntitle: {t}\ndescription: {d}\n---\n'
help_('10-first-steps', 1, 'empty-map', 'Why is my map empty?', 'Usually the element has no height.', '''
1. Check that the element has a height. A `div` without content is zero pixels high.
2. Open the console of the browser. A message with `401` or `403` means that the [key](/docs/authentication/) is wrong or not allowed on this domain.
3. Load the page without extensions. Some of them block requests for tiles.

If the area is gray and not white, the map works but the tiles do not arrive. That is almost always the key.
''', 12)
help_('10-first-steps', 2, 'marker-in-the-sea', 'Why is my marker in the sea?', 'Longitude and latitude are swapped.', '''
Cairn expects longitude first: `[7.65, 45.97]`. Google Maps and most phones show latitude first. Swap the two numbers.
''', 20)
help_('10-first-steps', 3, 'which-key', 'Which key do I need?', 'A public one in the browser, a secret one on the server.', '''
Use the key that starts with `pk_` in pages and apps, and the one that starts with `sk_` on your server. [Authentication](/docs/authentication/) explains the difference.
''', 28)
help_('10-first-steps', 4, 'free-plan', 'What is included for free?', '50,000 map views a month, with every feature.', '''
The free plan has every feature. It includes 50,000 map views a month, 60 routes a minute and one offline area. You do not need a card to sign up.
''', 34)
help_('20-account-and-billing', 1, 'invoices', 'Where are my invoices?', 'Under Settings, Billing.', '''
Open **Settings → Billing**. Every invoice is there as a PDF. To send them to your accounting team, add an address under **Invoices to**.
''', 15)
help_('20-account-and-billing', 2, 'invite-people', 'How do I invite my team?', 'Under Settings, People.', '''
Open **Settings → People**, press **Invite** and choose a role. Developers can create keys. Only owners see the billing.
''', 22)
help_('20-account-and-billing', 3, 'cancel', 'How do I cancel?', 'At any time, to the end of the month.', '''
Open **Settings → Billing** and choose **Change plan → Free**. Your plan runs until the end of the month. Keys and styles stay in your account.
''', 40)
help_('30-data', 1, 'wrong-name', 'A name on the map is wrong', 'Report it with one click.', '''
Right-click the name and choose **Report a mistake**. Most corrections appear within two weeks. If the mistake is in OpenStreetMap, we also correct it there.
''', 18)
help_('30-data', 2, 'how-old', 'How old is the map?', 'Roads change weekly, heights once a year.', '''
| Data | Updated |
| --- | --- |
| Roads and paths | Every week |
| Names and places | Every week |
| Heights | Once a year |
| Aerial photos | Every one to three years |
''', 26)
help_('30-data', 3, 'credit', 'Do I have to name Cairn on the map?', 'Yes, with the small line that is already there.', '''
The line in the lower corner names the sources of the data. Please do not hide it. You may move it to another corner with `attribution: "top-right"`.
''', 45)


def up(slug, title, summary, ago, version, labels, body):
    D[f'updates/{slug}.md'] = f'---\ntitle: {title}\nsummary: {summary}\ndays_ago: {ago}\nversion: "{version}"\nlabels: {labels}\n---\n\n' + body.strip('\n') + '\n'


up('polar-style', 'Polar, a style for winter', 'Cold blues, quiet roads and room for many labels.', 5, '4.2', 'new', '''
Polar is made for ski areas and weather. Slopes above 30 degrees are shaded, and the names of peaks are larger than those of towns.

```ts
map.setStyle('polar');
```

The other styles now use the same shading, so slopes are easier to read everywhere. See [Styles](/docs/styles/).
''')
up('faster-routes', 'Routes in half the time', 'Hiking routes now take 90 milliseconds instead of 210.', 16, '4.1.2', 'improved', '''
We rewrote the part that compares slopes. The routes themselves are the same.

- Routes with `via` profit the most.
- Tables with more than 1,000 pairs are about three times as fast.
''')
up('safe-repeats', 'Repeat a request safely', 'Send your own key and nothing happens twice.', 30, '4.1', 'new, improved', '''
`POST` requests accept the header `Idempotency-Key`. If the connection breaks, send the same request again: you get the first answer, and no second area is created.

```http
Idempotency-Key: 4f1c9a
```
''')
up('height-model', 'Finer heights in Norway and New Zealand', 'One point every two meters instead of ten.', 47, '4.0.3', 'improved', '''
Profiles in both countries are now as detailed as in the Alps. Climbs that you saved earlier can differ by a few meters.
''')
up('fixed-labels', 'Labels no longer jump while zooming', 'And two smaller corrections.', 58, '4.0.1', 'fixed', '''
- Labels keep their place while the reader zooms.
- `map.fit` respects the padding on phones.
- The Python library closes its connections when a script ends.
''')
up('version-4', 'Cairn 4', 'New styles, offline areas in the browser and a smaller library.', 74, '4.0', 'new', '''
Version 4 is a third smaller and draws contour lines on the graphics card.

- Four new styles
- Offline areas in the browser
- Types for every function

> [!NOTE]
> `map.addMarker` is now `map.marker`. The old name works until version 5 and writes a warning to the console.
''')
