# Live test workflow

1. Read the current task and relevant code. Check installed integrity when needed. Discover whether the game is running; coordinate idle/close only when needed for input or fresh code loading.
2. Copy complete save folders into a dedicated temporary directory. Record the existing custom-save override and hashes of normal saves. Never overwrite an existing override without retaining it.
3. Configure the game to use that copied location. Install only with the game closed, then launch through the user's normal Steam/Proton setup.
4. Discover the actual process, window and decoded script base. Verify the supported build, current module and resolved save_dir before any automation. Do not reuse historical PIDs or addresses.
5. Capture a before state and test the smallest relevant behavior. Keep character movement/resource changes inside copied saves. Native engine calls belong on the game thread, not arbitrary external threads.
6. Confirm input delivery and inspect after state/screenshots. Focus, UI hover and held-key repeat can invalidate assumptions. Avoid long input batches across loading/menu transitions.
7. For audio checks, capture only the game's output stream, never the microphone or unrelated desktop audio. Report measured evidence separately from subjective listening or the user's observations.
8. Close the identified test process, restore the previous override (or remove only your own temporary override), and compare normal saves. Preserve any user changes instead of reverting files to an old baseline.
9. Record what passed, what was not tested, installed hashes/core sizes if relevant, and cleanup status. Temporary evidence paths are not durable project dependencies.

Acknex debugging details and historical offsets are in docs/native-integration.txt and source. Raw decoded game material must remain private and outside package allowlists. No general live injector or durable GUI automation harness is shipped in this repository yet.
