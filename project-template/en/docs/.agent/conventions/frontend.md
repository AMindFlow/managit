---
summary: Guides visual design, interaction usability, client trust boundaries, and live verification for frontend, Web, and GUI interfaces.
read_when:
  - Designing or implementing a frontend, Web, or GUI user interface
  - Changing styling, layout, or interaction flow in a Web or other graphical interface
  - Verifying Web interface visuals and interactions in a real browser
---

# Frontend Implementation Convention

## User Intent and Visual Direction

- Follow the user's explicit scope and visual constraints first. Keep a minimal utility interface clean and focused. Skip complex animation and unnecessary decoration.
- When visual direction is open, choose a coherent spatial layout and two or three mature design references or principles before coding. Let the task guide the style and palette, and avoid defaulting to any one vendor's cool-gray aesthetic.

## Interaction and Usability

- Make the initial screen immediately usable. Give empty states a clear next action. Keep the primary action reachable without scrolling back, and give clear feedback on success and failure.
- Keep typography, table structure, and form hierarchy readable. Provide accessible click and tap targets and align DOM reading order with visual reading order across in-scope viewports.
- Trim redundant copy and preserve accessible labels, status and action feedback, and discoverable controls.

## Client and Server Trust Boundary

- In a client-server architecture, use client validation only to provide timely feedback. Enforce business rules, persistence constraints, and concurrency invariants on the server.

## Live Interface Verification

- Verify the interface in its real runtime before claiming completion. Render and exercise browser-based interfaces in a real browser across all in-scope viewports. Confirm zero console or page errors, zero horizontal overflow, and positive width and height for every available interactive control in each tested state. Verify native GUI layout and interactions in the actual application runtime.
