# Rule: Create a Document

## When to follow this rule

You are adding a new `.md` file under `docs/`.

If you are editing an existing doc, stop. Use `update-docs.md` instead.

## Steps

1. **One topic.** A doc owns one topic. If the title needs "and", write two docs.
2. **Pick the folder.**
   - `docs/lang/` — what Aether does and how to use it.
   - `docs/dev/` — how Aether is built.
3. **Name the file** in `SCREAMING_SNAKE_CASE.md`.
4. **Add front matter** at the top:

   ```
   ---
   layout: default
   title: "Aether — <Title>"
   ---
   ```

5. **Add the breadcrumb** under the front matter, for example
   `[Home](../index.md) › Developer Docs › <Title>`.
6. **Write in "this is what this does" style.** State what the thing does. Do not explain why the language exists.
7. **Write like Hemingway.** Short sentences. Plain words. One idea per sentence. Active voice. Show a concrete example instead of describing one.
8. **Keep it under 250 lines.** If it runs longer, split it into focused docs. Open each with a small table that links its siblings.
9. **Link, do not copy.** If another doc owns the topic, link to it.
10. **Verify every fact.** Open each file path. Run each command. Check each number against the code. Do not write a line count or a result you have not seen.
11. **Add the footer.** End with `---` and a previous/next line, for example
    `[← Start](START.md) &nbsp;&nbsp; [Next →](NEXT.md)`. A standalone doc ends with `[← Home](../index.md)`.
12. **Register the doc.** Add one row to each index:
    - the matching table in `docs/index.md`
    - the Documentation Index in `CLAUDE.md`
13. **Update `gh-pages`** if the doc is user-facing. See `docs/dev/GITHUB_PAGES.md`.

## What not to do

Do not paste content that another doc already holds.

Do not add a table of contents to a short doc.

Do not leave a doc out of both indexes. An unlisted doc will not be found.

## Check your work

```bash
# Must print 250 or fewer
wc -l docs/<area>/<NAME>.md

# Every relative link must point at a file that exists
grep -o '](\([A-Za-z_./#-]*\.md\)' docs/<area>/<NAME>.md
```

See `update-docs.md` for what to change in existing docs after a feature.
