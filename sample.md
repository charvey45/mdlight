# MdLight Stress Sample

## Contents

- [1. Purpose](#1-purpose)
- [2. Rendering modes](#2-rendering-modes)
  - [2.1 CommonMark baseline](#21-commonmark-baseline)
  - [2.2 GFM extras](#22-gfm-extras)
  - [2.3 Auto detection](#23-auto-detection)
- [3. Tables and alignment](#3-tables-and-alignment)
  - [3.1 Simple table](#31-simple-table)
  - [3.2 Wide table](#32-wide-table)

## 1. Purpose

This document is intentionally dense.
It is designed to test an index feature, scrolling behavior, heading detection, and mixed markdown syntax.

### 1.1 What this sample should test

- Heading extraction
- Subheading nesting
- Long-document scrolling
- Mixed content rendering
- Dialect selection behavior
- Code block syntax highlighting

### 1.2 What this sample should not assume

> The viewer does not need to be perfect.
> It does need to remain readable and navigable.

## 2. Rendering modes

### 2.1 CommonMark baseline

CommonMark is the safe default when the document does not clearly need GFM extras.

#### 2.1.1 Baseline behaviors

- headings
- paragraphs
- blockquotes
- lists
- fenced code blocks

#### 2.1.2 Baseline limitations

- tables are not guaranteed
- task lists may be plain list items
- strikethrough may not render
- mermaid is usually just code

### 2.2 GFM extras

GFM adds practical extensions that show up in real-world docs.

#### 2.2.1 GFM features used below

- task lists
- tables
- autolinks
- strikethrough

#### 2.2.2 Why the picker matters

The picker should make it obvious which interpretation is being used.

### 2.3 Auto detection

Auto mode should look at the file and choose the most appropriate rendering mode.

#### 2.3.1 When to prefer GFM

- tables
- task lists
- strikethrough
- other GFM-only cues

#### 2.3.2 When to prefer CommonMark

- plain prose
- headings and paragraphs only
- documents with no GFM-specific constructs

## 3. Tables and alignment

### 3.1 Simple table

| Name | Role | Notes |
|---|---|---|
| Alice | Editor | Writes and revises content |
| Bob | Reviewer | Checks structure and consistency |
| Cara | Tester | Looks for layout regressions |

### 3.2 Wide table

| Section | Subsection | Expected behavior | Notes |
|---|---|---|---|
| Purpose | 1.1 | Explain scope | Should be easy to find |
| Rendering modes | 2.2 | Show GFM examples | Helps compare variants |
| Tables and alignment | 3.1 | Render columns | Good for width testing |

## 4. Quotes and callouts

### 4.1 Single quote

> A blockquote should stand apart from normal prose.
> It should still be easy to read when the document gets long.

### 4.2 Nested quote

> Top level quote.
>
> > Nested quote.
> >
> > - Nested item one
> > - Nested item two
>
> Back to the outer quote.

#### 4.2.1 Callout-style text

> **Note:** A good viewer should keep quotes visually distinct.
>
> **Tip:** Long documents are where navigation features start to matter.

## 5. Code blocks

### 5.1 Rust

```rust
use std::collections::BTreeMap;

fn count_words(text: &str) -> BTreeMap<&str, usize> {
    let mut counts = BTreeMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("markdown markdown preview preview rust");
    for (word, count) in counts {
        println!("{word}: {count}");
    }
}
```

### 5.2 Python

```python
def fib(n):
    a, b = 0, 1
    out = []
    for _ in range(n):
        out.append(a)
        a, b = b, a + b
    return out

print(fib(16))
```

### 5.3 SQL

```sql
SELECT section, subsection, notes
FROM sample_document
WHERE section IN ("Purpose", "Rendering modes", "Tables and alignment")
ORDER BY section, subsection;
```

#### 5.3.1 Extra code block

```javascript
const headings = [
  "Purpose",
  "Rendering modes",
  "Tables and alignment",
  "Quotes and callouts",
  "Code blocks",
  "Mermaid diagrams",
  "Lists and tasks",
  "Long-form notes",
  "Appendix"
];
console.log(headings.join(" | "));
```

## 6. Mermaid diagrams

### 6.1 Flowchart

```mermaid
flowchart TD
    A[Open sample.md] --> B{Dialect}
    B -->|Auto| C[Detect GFM features]
    B -->|CommonMark| D[Render baseline markdown]
    B -->|GFM| E[Render task lists and tables]
    C -->|Tables or tasks found| E
    C -->|Nothing special| D
    D --> F[Preview pane]
    E --> F
    F --> G[User reviews document]
```

### 6.2 Sequence diagram

```mermaid
sequenceDiagram
    participant U as User
    participant A as App
    participant P as Preview
    U->>A: Open a long markdown file
    A->>P: Render the document
    P-->>U: Show content and scrolling
    U->>A: Jump to a heading later
    A-->>U: Keep the outline visible
```

#### 6.2.1 More diagram text

Mermaid blocks are useful for architecture, workflows, and process maps.
Even when they are not rendered natively, they still test code fences and long-form document handling.

## 7. Lists and tasks

### 7.1 Ordered list

1. First item
2. Second item
3. Third item
4. Fourth item
5. Fifth item

### 7.2 Task list

- [ ] Review the outline
- [x] Confirm the index section exists
- [ ] Check table rendering
- [ ] Check code highlighting
- [ ] Check nested headings
- [ ] Check scrolling

### 7.3 Nested list

1. Outer one
   - Inner A
   - Inner B
     - Deep A
     - Deep B
2. Outer two
   - Inner C
   - Inner D
3. Outer three

#### 7.3.1 Extra nesting notes

The point of nested structure is to make the document harder to skim without an index.
That is exactly the kind of test an outline feature should help with.

## 8. Long-form notes

### 8.1 Scrolling test

This section is here to create height.
It repeats ideas in slightly different words so the preview needs vertical space.
It also gives the index feature something to jump over.

Here is a repeated paragraph block.

Markdown documents in the wild often grow organically.
They pick up sections, examples, notes, and code snippets over time.
A viewer should keep the structure obvious even when the content is messy.

Markdown documents in the wild often grow organically.
They pick up sections, examples, notes, and code snippets over time.
A viewer should keep the structure obvious even when the content is messy.

Markdown documents in the wild often grow organically.
They pick up sections, examples, notes, and code snippets over time.
A viewer should keep the structure obvious even when the content is messy.

### 8.2 More notes

- The app should tolerate long files.
- The app should keep the outline responsive.
- The app should not lose track of headings.
- The app should make scrolling predictable.
- The app should keep syntax-highlighted code readable.
- The app should show where each heading lives in the document.

#### 8.2.1 Additional filler

> A document with many headings is easier to navigate when the outline is visible.
>
> This is why index and jump-to-heading features are worth adding.

##### 8.2.1.1 Even more filler

If you can move through this sample comfortably, the app is probably handling document structure well enough for real notes.

## 9. Appendix

### 9.1 Reference headings

- Purpose
- Rendering modes
- Tables and alignment
- Quotes and callouts
- Code blocks
- Mermaid diagrams
- Lists and tasks
- Long-form notes

### 9.2 Final note

> End of sample.

### 9.3 Tail section

This tail section exists mostly to keep the document long.
It helps verify that the preview remains stable near the bottom.
It also gives an index feature a chance to jump to a late heading.

- Alpha
- Beta
- Gamma
- Delta
- Epsilon
- Zeta
- Eta
- Theta
- Iota
- Kappa
- Lambda
- Mu
- Nu
- Xi
- Omicron
- Pi
- Rho
- Sigma
- Tau
- Upsilon
- Phi
- Chi
- Psi
- Omega
