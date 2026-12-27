# Make a theme

A theme is a file with code. Variables set the colors, corners, spacing, sizes, font and wallpaper of
Mystify, and where some of its parts are. A [script](#scripts) lets it change while the music plays. If you
don't write code, you can [use the pickers in Settings](#without-code).

## Pick a ready-made theme

**Settings → Appearance** starts with three choices: Liquid Glass, Mystify and **Themes**. The last
one opens the gallery. A theme from there sets the whole look, including the layout it is made for.

Four of them have a script. Dynamic puts the cover of the song behind the app and has a button for light
and dark colors, Chameleon colors every panel to match the cover, Daylight follows the clock, and Spectrum
goes through the rainbow once per song. What you can change about them is below the gallery.

Liquid Glass has the ready-made themes only. Your own themes use the Mystify layout.

## Make your own

1. Open **Settings → Appearance**, choose the **Mystify** layout and then **Themes**.
2. Choose **New theme**. Mystify makes a file with the look you have now and opens it. You can also pick a
   ready-made theme for that layout and choose **Change a copy** to start with everything it has.
3. Change the [variables](#variables) and the [script](#scripts), then save. The app follows about a second
   later.

**Edit code** below your theme opens the file again. **Themes folder** has all of your files, with a copy of
this guide.

**Remove theme** takes your theme off the list. Its file stays in the themes folder with `.bak` at the end.
Take that ending away to get the theme back.

### Without code

Open **Change without code** below your theme. **Colors**, **Shapes and sizes** and **Arrangement** have
pickers for most variables. For another font, type its name under **Font**. It has to be installed on your
computer. Mystify writes what you choose into the file and saves as you go.

## Share a theme

The quick way is **Copy theme** below your theme. Paste it into a chat or a post. Whoever wants it copies
that text and presses **Ctrl+V** in Mystify.

A wallpaper doesn't fit into text, so send the files of a theme that has one:

1. Choose **Themes folder** in **Settings → Appearance**.
2. Send the `.css` file of your theme and the picture.

To use a theme somebody sent you, drop the `.css` file on the Mystify window, or choose
**Add theme…**. Keep its wallpaper in the same folder when you do, and Mystify takes both.

A theme can only change how the app looks. That goes for one with a script too: it can't control the
music, see your library, open files or reach the internet.

To have everybody find your theme in the gallery, see [Add a theme to the gallery](#add-a-theme-to-the-gallery).

## What is in the file

Every `.css` file in the themes folder is a theme.

```css
/*
 * @name Neon night
 * @author You
 * @layout spotify
 * @about City lights after dark.
 */

:root {
  --bg-top: #1b1140;
  --bg-bottom: #07050f;
  --panel: #120c26;
  --raised: #1f163d;
  --hover: #2e2158;
  --text: #f4efff;
  --muted: #b9add9;
  --accent: #3df5c4;

  --button-radius: 6px;
  --cover-radius: 2px;

  --font: "Segoe UI";
  --wallpaper: url("city.jpg");
  --wallpaper-dim: 40%;
}
```

You can leave out anything. Buttons and the play button take their colors from the main ones unless
you set them. A complete example to start from:
[neon-night.css](https://github.com/Angelydapeely56/Mystify/blob/main/docs/examples/neon-night.css).

The lines at the top are optional:

| Line | What it does |
| --- | --- |
| `@name` | The name in Settings. Without it, the name of the file |
| `@author` | Who made it |
| `@layout` | `spotify`, which is the Mystify layout. Only themes of the gallery can have `glass` for Liquid Glass |
| `@about` | What it is like, in a short sentence. The gallery shows it |

## Variables

### Colors

| Variable | Colors |
| --- | --- |
| `--bg-top`, `--bg-bottom` | The background, from top to bottom |
| `--bg-glow` | The glow in the background |
| `--accent` | Highlights and active controls |
| `--text`, `--muted`, `--faint` | Text, from strongest to weakest |
| `--ink` | Text and icons on top of bright colors |
| `--panel`, `--raised`, `--hover` | Panels, the cards on them, and cards under the pointer |
| `--panel-border` | A line around the panels of the Mystify layout. Without it there is none |
| `--popup` | Menus and dialogs |
| `--button-bg`, `--button-hover-bg`, `--button-color`, `--button-border` | Buttons |
| `--button-active-bg`, `--button-active-color` | Selected buttons |
| `--play-bg`, `--play-color` | The play button |
| `--icon-color`, `--icon-hover-bg` | Buttons that are only an icon |
| `--surface-bg`, `--surface-border` | Cards and settings |

Colors can be `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`, `hsl()` or `hsla()`. `var(--name)` works too.

Liquid Glass panels are see-through, so `--panel`, `--raised` and `--hover` show mostly in the
Mystify layout. The playing song tints the glow of the Liquid Glass background. Set `--bg-glow` to
keep one color, or `transparent` for no glow.

### Shapes and sizes

| Variable | Sets | From | To |
| --- | --- | --- | --- |
| `--panel-radius` | Corners of panels | `0px` | `40px` |
| `--card-radius` | Corners of cards and settings | `0px` | `30px` |
| `--button-radius` | Corners of buttons | `0px` | `30px` |
| `--cover-radius` | Corners of covers. Small covers get less | `0px` | `40px` |
| `--gap` | Space between panels | `4px` | `28px` |
| `--row-height` | Height of a song in a list | `38px` | `64px` |
| `--cover-size` | Width of covers on Home and in shelves | `120px` | `260px` |

Values outside these limits are set to the nearest one, so pages always have room.

### Arrangement

These change where things are and how they are drawn. The first value is the usual one.

| Variable | Values | What it does |
| --- | --- | --- |
| `--player` | `bottom`, `top` | Where the player is. `top` puts it below the search |
| `--library` | `left`, `right` | The side of the window where the library is. One that hides itself always comes from the left edge |
| `--player-frame` | `off`, `on` | A panel of its own around the player |
| `--panel-titles` | `off`, `on` | The name of each panel on its upper edge, as in a terminal |
| `--lists` | `plain`, `lines`, `stripes` | Lines between songs, or every second one shaded |
| `--title-case` | `normal`, `upper`, `lower` | The letters of page and section titles |
| `--player-cover` | `square`, `record` | `record` turns the cover in the player into a record that spins while it plays |
| `--player-album` | `off`, `on` | The name of the album below the artist in the player |
| `--backdrop` | `none`, `cover`, `moving` | The blurred cover of the song behind see-through panels. `moving` lets it drift while music plays |
| `--page-tint` | `0%` to `100%` | How much of the cover's color shows at the top of a page |

`--player`, `--library`, `--player-frame`, `--panel-titles`, `--backdrop` and `--page-tint` belong to the
Mystify layout. Liquid Glass always has the cover behind it. In Settings, all but the last are under **Change without code → Arrangement**.

### Glass

| Variable | Sets |
| --- | --- |
| `--blur` | How blurred the glass is, such as `28px` |
| `--glass-opacity`, `--button-opacity`, `--surface-opacity` | How solid something is, from `0` to `1` |

### Font and wallpaper

| Variable | Sets |
| --- | --- |
| `--font` | The font, by the name it has in your system |
| `--title-font` | Another font for big titles. Without it they use `--font` |
| `--wallpaper` | A `png`, `jpg` or `webp` picture in the themes folder, up to 16 MB |
| `--wallpaper-dim` | How much the picture is darkened. `45%` unless you set it |

These four work only in theme files. A **Custom background** chosen in Settings goes over the
wallpaper of the theme.

### Light themes

A theme with a light `--bg-top` is a light theme. Lines, sliders and cards under the pointer turn dark by
themselves, so you only choose the colors. Set `--text`, `--muted` and `--faint` to dark ones.

## Scripts

A theme can have one `<script>` with JavaScript, after the variables. It runs while the theme is chosen:

```html
:root {
  --bg-top: #101418;
  --panel: #1a2128;
  --accent: #8fc7ff;
}

<script>
const { theme, Player, settings } = Mystify;

settings.define([{ id: "soft", type: "toggle", label: "Soft colors", default: false }]);

function paint() {
    const cover = Player.data?.item?.color;
    if (!cover) return theme.reset();
    const accent = theme.shade(cover, 0.7, settings.get("soft") ? 0.4 : 1);
    theme.set({ accent: theme.readable(accent, "#1a2128") });
}

Player.addEventListener("colorchange", paint);
settings.onChange(paint);
paint();
</script>
```

`theme.set` takes the variables above without the dashes: `--bg-top` is `bgTop`. Each call replaces the one
before, and what you leave out comes from the file. Colors fade over to the new ones. The font and wallpaper
can't be set this way.

| Call | What it does |
| --- | --- |
| `theme.set({ … })`, `theme.reset()` | Sets variables, or goes back to those in the file |
| `theme.readable(color, on, least)` | The color, made lighter or darker until it can be read on `on`. `least` is the contrast, `4.5` unless you set it |
| `theme.shade(color, lightness, saturation)` | The same color with another lightness, from `0` to `1`. The last number is the most saturation it may have |
| `theme.mix(a, b, t)` | A color between two others. `t` goes from `0` to `1` |
| `theme.hsl(hue, saturation, lightness)` | A color from its hue in degrees |
| `theme.contrast(a, b)` | From `1` to `21` |
| `Player.data.item.color` | The color of the cover, or `null` until it is known |
| `Player.addEventListener("colorchange", fn)` | Another song, or its color is known now. There are also `songchange`, `onplaypause` and `onprogress` |
| `Player.getProgressPercent()` | How far the song is, from `0` to `1` |
| `settings.define([ … ])`, `settings.get(id)`, `settings.onChange(fn)` | Options that people see below the theme in Settings |
| `new Mystify.Topbar.Button(label, icon, fn)` | A button at the top of the app |
| `setInterval(fn, ms)` | For what changes with time |

These calls take colors as `#rrggbb`. If something in your script goes wrong, the message is below the
theme in Settings. The [themes of the gallery](https://github.com/Angelydapeely56/Mystify/tree/main/themes)
are good examples to start from.

A script can also show a short message and use keyboard shortcuts. For anything beyond the look of the app,
such as skipping songs or using the internet, write an
[extension](https://github.com/Angelydapeely56/Mystify/blob/main/docs/extensions.md). People choose what
an extension may do, and nobody is asked about a theme.

## What a theme can't change

Mystify is not a web page, so other CSS has no effect. Apart from what is under
[Arrangement](#arrangement), a theme can't move parts of the app, or hide them. Some of that is in Settings:

- **Settings → Appearance** has the layout, the zoom, the columns of song lists and a library that
  shows only covers.
- Drag the edge of the library or the right panel to make it wider.
- The sections on Home can be moved and hidden.

## Change every theme at once

**Custom CSS (hot-reload)** in **Settings → Appearance** opens `custom.css`. What you set there goes on
top of whichever theme you choose. It takes the same variables, except the font and wallpaper ones.

## Colors from an extension

An extension has `Mystify.theme` too. What it sets goes on top of the theme, its script and `custom.css`.

## Add a theme to the gallery

The themes of the gallery are the `.css` files in the
[`themes`](https://github.com/Angelydapeely56/Mystify/tree/main/themes) folder of the repository.
Yours can be the next one:

1. Fill in `@name`, `@author`, `@layout` and `@about`.
2. Set at least `--bg-top`, `--bg-bottom`, `--panel`, `--raised`, `--hover`, `--text`, `--muted` and
   `--accent`. Leave out `--wallpaper`, because pictures don't come with the app.
3. Put the file in `themes` and add its name to `FILES` in
   [`gallery.rs`](https://github.com/Angelydapeely56/Mystify/blob/main/crates/mystify/src/themes/gallery.rs).
4. Run `cargo test -p mystify gallery`. It tells you when a text would be hard to read on its background.
5. Open a pull request with a screenshot.

If you don't use Git, [suggest your theme](https://github.com/Angelydapeely56/Mystify#suggest-a-feature)
with the file and a screenshot, and somebody can add it for you.

The color sets below **Colors** are one line each in
[`themes.rs`](https://github.com/Angelydapeely56/Mystify/blob/main/crates/mystify/src/themes.rs).
