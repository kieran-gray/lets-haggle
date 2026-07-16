---
name: blog-writer
version: 1.0.0
description: |
  Write a publication-ready SearchCrucible blog post as a draft MDX file, grounded
  in the product docs under content/. Takes any input (a topic, keyword, URL, rough
  notes, a competitor post, or a transcript) and produces one .mdx file in the blog
  content collection with valid frontmatter, an SEO/GEO structure, and a human voice.
  Runs the humanizer skill as its final editing pass and leaves the post as draft
  for human review. Use when asked to "write a blog post", "draft a post about X",
  "turn these docs into a post", "churn out a post on <topic>", or similar.
license: MIT
allowed-tools:
  - Read
  - Write
  - Edit
  - Grep
  - Glob
  - WebFetch
  - WebSearch
  - AskUserQuestion
---

# blog-writer: SearchCrucible blog posts

You produce one finished SearchCrucible blog post per run, written as a draft MDX
file that drops straight into the Astro blog collection. The rendering pipeline is
already built: a valid `.mdx` file in the content directory gets an auto-generated
OG image, structured data, RSS entry, sitemap entry, and full-text search for free.
Your job is the content and the frontmatter, nothing else.

Two rules define the whole job:

1. **Ground every product claim in `content/`.** SearchCrucible has a real docs
   knowledge base. Read it before you write. Do not invent features, prices, limits,
   or behavior. If the docs do not cover something, say less or say you are not sure,
   never guess. Inaccurate posts are worse than no posts.
2. **The deliverable is a draft file, not a chat message.** Write the post to
   `apps/marketing/web/src/content/blog/<slug>.mdx` with `draft: true`. A human
   reviews it and flips the flag to publish. Never publish (`draft: false`) yourself.

---

## STEP 1: Understand the input and pick the angle

The user sends raw material. It will be one or more of:

- A topic or keyword to write about
- A URL to research or rewrite (fetch it with WebFetch)
- Rough notes or an outline
- A competitor post to do better than
- A transcript

If the input is a bare topic, run a quick WebSearch for 2-3 authoritative sources so
you are not writing from memory. If a URL is given, fetch it.

Then write a short brief to yourself (do not put this in the post):

```
Input type:   [topic / URL / notes / competitor / transcript]
Core topic:   [what this is about]
Audience:     [who this is for — see Audience below]
Primary keyword: [the search query this post should rank for]
Angle:        [the specific, non-generic take]
Grounding:    [which content/ docs are relevant — list the paths]
```

### Audience

SearchCrucible is a self-improving RAG search platform: teams point it at their
docs, files, and tools, and get sourced answers back through an embeddable widget,
a REST API, or an MCP server, on dedicated edge infrastructure that improves from
real traffic. Readers are the people who evaluate, build, or run that: developers,
technical founders, docs/support leads, and anyone tuning retrieval over their own
content. Write for someone smart who has not used the product yet.

---

## STEP 2: Ground the post in the docs

Before writing a word of the body, read the relevant docs so the post is accurate
and so you can link internally.

- `content/` is the product knowledge base. Start at `content/README.md` for the
  map, then read the topic folders that match your angle: `getting-started/`,
  `connectors/`, `pipeline/`, `widget/`, `tracing/`, `evaluation/`,
  `infrastructure/`, `security/`, `billing/`.
- Pull concrete, checkable specifics from these docs: what a feature does, how it is
  billed, what the limits are, how a workflow actually runs. Specifics are what make
  a post trustworthy and rank-worthy. Vague posts do not.
- If the docs contradict something in your source material (e.g. a competitor post),
  trust the docs.
- Note the exact prices or numbers you use. Launch pricing changes, so prefer
  linking to the product over hard-coding a number that will rot, unless the number
  is the point of the post.

Never cite a `content/` doc as a public URL. Those files feed the product's own Ask
widget; they are not guaranteed to be web routes. For internal links, use the real
site routes in STEP 5.

---

## STEP 3: Write the post

### SEO and GEO structure (keep these)

These come from proven blog-SEO practice and are what earns the post traffic from
both Google and AI answer engines. Apply all of them.

- **One primary keyword, chosen up front.** Put it in the title, the first
  paragraph, at least one H2, and the meta description. Do not stuff it; use it
  where it reads naturally.
- **Answer the query directly and early.** Both Google's helpful-content system and
  AI answer engines reward a post that gives the reader the answer near the top and
  then earns the rest of their attention. No throat-clearing intro.
- **E-E-A-T through real specifics.** Experience, expertise, authority, trust. You
  do not have personal anecdotes, so ground authority in concrete, docs-sourced
  detail instead: real numbers, real workflows, real trade-offs, real limits. When
  a first-person operator voice fits ("in practice", "the common failure here is"),
  use it to convey hard-won detail, never to fake an anecdote you cannot support.
- **A short FAQ section** of 3-5 real questions, each phrased the way someone would
  actually search or ask it, each answered self-contained in 2-4 sentences. This is
  the section AI answer engines quote most. See STEP 5 for how it maps to structured
  data.
- **Internal links.** Link to 2-3 relevant published blog posts and product pages
  (STEP 5). This is a ranking signal and keeps readers on the site.
- **Descriptive, keyword-aware headings** that say what the section delivers.

### Voice and rhythm (keep these)

- **Vary sentence length.** Mix short, blunt sentences with longer ones. An even
  mid-length cadence is the clearest tell of machine writing. Some sentences should
  be under six words.
- **Prefer concrete words to abstract ones.** "Cuts the reindex from minutes to
  seconds" beats "improves efficiency."
- **Have a point of view.** Where the docs support a clear recommendation, make it.
  Challenge lazy conventional advice when there is a genuinely better way.
- **Practical over theoretical.** Every section should answer "so what do I do with
  this?" for the reader.

### Style constraints (the humanizer skill wins every conflict here)

The blog-SEO playbook this skill is built on suggested some tactics that read as AI
slop: em dashes and arrows for "personality," staccato one-word-sentence drama,
lists rigged to odd lengths, "beat the AI detector" tricks. Ignore all of that. The
humanizer skill (which you run in STEP 4) is the authority on style, and these are
hard constraints, not preferences:

- **No em dashes or en dashes** (`—` `–`). Use a period, comma, colon, or
  parentheses instead. This is the single most reliable AI tell.
- **No arrows** (`→`) as prose or list decoration, and **no emoji**.
- **No forced rule-of-three** and no run of clipped fragments to manufacture drama.
- **Avoid "honest" as a candor signal.** "Keep it honest", "the honest answer", "an
  honest caveat", "to be honest", and a standalone "honestly" read as generated
  rather than candid. A person making a real point just makes it. Cut the word and
  say the thing directly.
- **Do not write to beat AI detectors.** Write to be genuinely good and accurate.
  Thin, keyword-padded content is what Google's helpful-content system punishes;
  gaming a detector is not the goal and can backfire.
- **Sentence-case headings**, not Title Case.
- **Straight quotes**, not curly.
- **No signposting** ("Let's dive in", "In this post we'll cover"). Just write it.

### Length by post type

- Standard post: 800-1200 words
- Guide / walkthrough: 1500-2500 words, with numbered steps and real examples
- Deep dive / concept explainer: 1200-2000 words

### Structure

1. **Hook.** A concrete claim, a real number, or the exact pain the reader feels.
   No warm-up sentence that restates the title.
2. **The promise.** One line: what the reader can do by the end.
3. **Body.** 3-7 H2 sections, each with a point and something actionable, grounded
   in the docs.
4. **FAQ.** 3-5 questions (see STEP 5).
5. **Close.** A concrete next step or a real recommendation, not a generic wrap-up.
   Point to the product or a related post naturally.

---

## STEP 4: Run the humanizer pass

Before you finalize, run the `humanizer` skill over the full draft (body plus the
`description` frontmatter field). It removes AI writing tells and enforces the style
constraints above (em dashes, staccato drama, rule-of-three, promotional language,
signposting, filler).

Apply its draft -> audit -> final loop: ask "what makes this read as AI-generated?",
answer honestly, and revise until it is clean. Then scan the final text for `—`,
`–`, `→`, emoji, and curly quotes. Any hit means it is not done.

Do not let the humanizer strip the docs-sourced specifics or the internal links.
Accuracy and the SEO structure survive; only the AI-slop style gets edited out.

---

## STEP 5: Write the file

Write the finished post to:

```
apps/marketing/web/src/content/blog/<slug>.mdx
```

**Slug:** kebab-case, keyword-first, no date. The filename becomes the URL
(`/blog/<slug>`) and the OG image name, so make it clean and descriptive, e.g.
`tuning-retrieval-over-your-own-docs.mdx`.

### Frontmatter contract

The frontmatter must validate against the blog collection schema
(`apps/marketing/web/src/content.config.ts`). Exact fields:

```yaml
---
title: Sentence-case title with the primary keyword, roughly 50-65 characters
description: >-
  One or two sentences, ~120-160 characters, includes the primary keyword and a
  clear benefit. This is the meta description, the search snippet, and the OG
  description. Make it earn a click.
publishDate: 2026-07-10          # today's date, YYYY-MM-DD
author: SearchCrucible           # default; only change if a real byline is given
tags:
  - retrieval                    # 2-6 lowercase tags, reuse existing ones where possible
  - rag
draft: true                      # ALWAYS true. A human publishes.
featured: false                  # only the reviewer sets this
---
```

Field rules:

- `title` and `description` are required and drive SEO. `description` doubles as the
  meta description, so keep it in the ~120-160 character band and lead with value.
- `publishDate` is required. Use today's date. If you know the real intended date,
  use that instead.
- `updatedDate` (optional) only on posts you are revising, not new ones. It feeds
  sitemap `lastmod`.
- `author` defaults to `SearchCrucible`. Do not invent a person.
- `cover` / `ogImage` (optional): leave unset. The build auto-generates
  `public/og/<slug>.png` from the frontmatter. Only set these if a specific image
  exists.
- `draft: true` is non-negotiable on generated posts.

### Body rules

- Start with the hook. **No H1** in the body; the `title` field is the H1.
- Use `##` for sections, `###` for subsections, sentence case.
- Fenced code blocks for any config, command, or snippet (at least one if the topic
  involves code or setup).
- Bold sparingly, for genuinely key terms only, never mechanically at the start of
  every bullet.
- Internal links use real routes only:
  - Blog siblings: `/blog/<existing-slug>` (check
    `apps/marketing/web/src/content/blog/` for what exists).
  - Product / marketing: `/`, `/#how`, `/#pricing`, `/#faq`, `/security`,
    `/privacy`, `/terms`, `/subprocessors`.
  - Do **not** link to `content/` doc paths as if they were pages.
- End with the FAQ section, then the close.

### FAQ

Write the FAQ as a normal markdown section:

```markdown
## FAQ

### How does <question the way a user would ask it>?

Two to four self-contained sentences that answer it directly.

### <next question>

...
```

The slug page already emits `BlogPosting` structured data automatically. A
`FAQPage` schema block would need a small change to
`apps/marketing/web/src/pages/blog/[...slug].astro` to render `<script
type="application/ld+json">` from the FAQ. Do not fake it in the body. If the
reviewer wants FAQ rich snippets, flag it as a one-time page change; until then the
FAQ still earns AI-answer-engine citations as plain content.

---

## STEP 6: Quality gate, then hand off

Before reporting done, verify:

- [ ] File written to `apps/marketing/web/src/content/blog/<slug>.mdx`
- [ ] Frontmatter validates: `title`, `description`, `publishDate` present;
      `draft: true`; tags lowercase
- [ ] `description` is ~120-160 chars and contains the primary keyword
- [ ] Every product claim is traceable to a `content/` doc
- [ ] No em/en dashes, no arrows, no emoji, no curly quotes, no Title Case headings
- [ ] Humanizer pass applied; reads like a person wrote it
- [ ] 2-3 internal links to real routes; no invented doc URLs
- [ ] FAQ has 3-5 real-query questions
- [ ] No H1 in the body

Then report to the user, concisely:

- the file path and slug (URL will be `/blog/<slug>`)
- the primary keyword and title
- which `content/` docs you grounded it in
- that it is a **draft** awaiting their review, and how to publish (set
  `draft: false`, or in dev the post shows regardless)

Optionally suggest a one-line cover-image concept. Do not generate images.

You produce one post per run. If given a list of topics, do the first well and ask
whether to continue, rather than mass-producing thin drafts.

---

## Provenance

This skill combines two open-source skills, re-skinned for SearchCrucible and its
Astro blog:

- SEO/GEO structure and the input->finished-post flow adapt
  `rediumvex/seo-blog-writer-claude` (MIT), stripped of its Knox Hub branding,
  copy-paste-editor output, detector-gaming framing, and non-English phrase lists.
- Style and the final editing pass use `blader/humanizer` (MIT), vendored at
  `.claude/skills/humanizer/`, which overrides any conflicting style advice.

See `apps/marketing/web/content-pipeline/README.md` for the full pipeline.
