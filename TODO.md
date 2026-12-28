# EasyCAD TODO

## Open regressions

First observed during the steps below; causes are not confirmed. Add a regression test for each fix where possible.

- [ ] **Move (Step 1):** Select a line and circle, choose a base point and destination, and verify both move by the same displacement without changing size or count.
- [ ] **Copy (Step 1):** Repeat with Copy. Verify the originals stay put and exactly one copy of each appears at the destination.
- [ ] **Endpoint snapping (Step 2.3):** Draw from near an existing endpoint. Verify the marker appears and the committed coordinates match the endpoint at different zoom levels.
- [ ] **Typed line length (Step 2.3):** Place the first point, move the cursor to establish direction, enter a length, and confirm. Verify the committed length and direction in normal and Ortho modes. Editing length through Properties works; compare those paths.

## Architecture roadmap

- [x] 1. Extract `Document` from `State`.
- [x] 2.1. Introduce double-precision `Point2`.
- [x] 2.2. Move GPU instance types and layouts to `graphics`.
- [x] 2.3. Replace line vertices with `Point2` endpoints. See regressions above.
- [ ] 2.4. Use `Point2` centers and `f64` radii for circles. Update import, input, properties, snap candidates, and GPU conversion.
- [ ] 2.5. Move rendering conversions and theme-dependent colors into `graphics`.
- [ ] 2.6. Remove leftover graphics dependencies from geometry and extend precision and edge-case tests.
- [ ] **Geometry checkpoint:** Run `cargo check` and `cargo test`. Check both sample `.cad` files, DXF import, circle previews, typed radius, selection, and property edits. Reproduce the four issues above; resolve geometry errors before continuing.
- [ ] 3. Move geometry operations out of `State`.
- [ ] 4. Compile `.cad` into a temporary document without `State`; report diagnostics before replacing the active drawing.
- [ ] 5. Extract file handling. Replace the hardcoded DXF save path and prevent silent loss of unsupported entities.
- [ ] 6. Extract editor state, including active tools and preview coordinates.
- [ ] 7. Separate selection from entities and introduce stable entity IDs.
- [ ] 8. Move GPU resources into `Renderer`.
- [ ] 9. Route keyboard and UI commands through shared actions.
- [ ] 10. Split input handling into individual tools.
- [ ] 10.1. Fix and retest outstanding interaction regressions above.
- [ ] 11. Implement undo/redo with one history entry per committed operation.
