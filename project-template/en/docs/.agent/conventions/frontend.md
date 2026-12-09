---
summary: Guides visual design, HCI and browsing experience, client trust boundaries, and live verification for frontend, Web, and GUI interfaces.
read_when:
  - Designing or implementing a frontend, Web, or GUI user interface
  - Changing styling, layout, or interaction flow in a Web or other graphical interface
  - Verifying Web interface visuals and interactions in a real browser
---

# Frontend Implementation Convention

## User Intent and Visual Direction

- Follow the user's explicit scope and visual constraints first. Keep a minimal utility interface clean and focused. Skip complex animation and unnecessary decoration.
- When visual direction is open, choose a coherent spatial layout and two or three mature design references or principles before coding. Let the task guide the style and palette, and avoid defaulting to any one vendor's cool-gray aesthetic.

## HCI & Browsing Experience Philosophy

### Canvas-First and Progressive Disclosure

- Reserve the primary viewport canvas for frequent browsing, scanning, and reading. Give content visual priority and keep frequent actions visible and close at hand.
- Use clearly labeled buttons to open modal dialogs, drawers, or popovers on demand for infrequent or transient actions such as creating, editing, or configuring. Avoid giving inline forms permanent browsing width. On dismissal, restore the prior browsing position and return focus to the trigger.
- Reserve persistent side-by-side panes for workflows whose core task requires authoring while viewing live output or comparing material.

### Proactive Application of Established HCI Principles

During layout design and interaction review, actively consult and apply mature principles suited to the task, platform, and input method. Turn those principles into verifiable interface decisions.
Draw on [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/layout), [Material 3](https://m3.material.io/foundations/desktop/components),
[Norman’s *The Design of Everyday Things*](https://www.nngroup.com/books/the-design-of-everyday-things/), [Nielsen’s usability heuristics](https://www.nngroup.com/articles/ten-usability-heuristics/),
[Tufte’s data-ink discipline](https://www.edwardtufte.com/book/the-visual-display-of-quantitative-information/), and [*Refactoring UI*](https://refactoringui.com/).

- **Hick’s Law.** Prioritize choices for the current task, defer infrequent options, and trim distracting interface chrome so users can decide quickly.
- **Fitts’s Law.** Make click and tap targets clear, large enough, and well spaced. Place actions close to the content or point of use they affect.
- **Gestalt proximity and visual rhythm.** Group with whitespace, alignment, and typographic hierarchy first. Use consistent spacing to establish rhythm and add borders where needed.
- **Recognition over recall.** Show available actions and current state with scannable labels, sensible defaults, and explicit state cues to reduce memory load.
- **Immediate feedback.** Acknowledge actions as they occur. Show progress for longer operations and clearly report success or failure.

## Interaction and Usability

- Make the initial screen immediately usable. Give empty states a clear next action. Keep the primary action reachable without scrolling back, and give clear feedback on success and failure.
- Keep typography, table structure, and form hierarchy readable. Provide accessible click and tap targets and align DOM reading order with visual reading order across in-scope viewports.
- Trim redundant copy and preserve accessible labels, status and action feedback, and discoverable controls.

## Client and Server Trust Boundary

- In a client-server architecture, use client validation only to provide timely feedback. Enforce business rules, persistence constraints, and concurrency invariants on the server.

## Live Interface Verification

- Verify the interface in its real runtime before claiming completion. Render and exercise browser-based interfaces in a real browser across all in-scope viewports. Confirm zero console or page errors, zero horizontal overflow, and positive width and height for every available interactive control in each tested state. Verify native GUI layout and interactions in the actual application runtime.
