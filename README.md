# Pokémon Damage Calculator (A Rust + WebAssembly Project)

## Overview

This project is a web-based Pokémon damage calculator, inspired by tools like Pokémon Showdown. The core calculation logic is written in Rust and compiled to WebAssembly (Wasm) for high-performance execution in the browser. The user interface is built with HTML and vanilla JavaScript, providing a dynamic experience by fetching Pokémon data live from the PokéAPI.

This project serves as a practical example of integrating a powerful Rust backend with a modern web frontend.

## Technologies Used

*   **Rust:** For the core calculation logic, ensuring performance and type safety.
*   **WebAssembly (Wasm):** As the compilation target to run the Rust code in the browser.
*   **`wasm-pack`:** The tool used to build, package, and generate the JavaScript interoperability layer.
*   **JavaScript:** To manage the user interface, handle user events, and fetch data from external APIs.
*   **HTML5:** For the structure and layout of the web application, including modern elements like `<datalist>` for a searchable input experience.
*   **PokéAPI:** As the live data source for all Pokémon stats, types, abilities, sprites, and more.

## Features

*   **Fully Dynamic UI:** Select Attacker and Defender Pokémon from a searchable list of all 1300+ known Pokémon, including alternate forms.
*   **Live Data Fetching:** Selecting a Pokémon instantly fetches its data from PokéAPI and populates the UI with its sprite, types, abilities, and base stats.
*   **Accurate Stat Calculation:** Implements the official in-game formulas to calculate a Pokémon's final stats based on its Level, Base Stats, EVs, and IVs.
*   **Complete Type Chart:** The calculation engine includes the full 18x18 type-effectiveness chart, correctly handling 2x weaknesses, 0.5x resistances, and 0x immunities.
*   **Core Damage Modifiers:** The damage formula correctly accounts for:
    *   Same Type Attack Bonus (STAB)
    *   Critical Hits
*   **EV Validation:** The UI provides real-time validation to ensure the total EVs for a Pokémon do not exceed the legal limit of 510.

## Our Development Journey

This project was built incrementally, focusing on creating a solid foundation and then adding features one by one.

1.  **The Foundation:** We began by establishing the core pipeline. We wrote a minimal Rust function, compiled it to Wasm, and successfully called it from JavaScript. This proved the concept and set up our build environment.

2.  **Core Logic (Test-Driven):** We shifted to pure Rust to build the calculation engine. We started with the complex 18x18 type chart. This was done in a test-driven manner, writing unit tests with `cargo test` to verify each interaction (super-effective, not-very-effective, immunity, 4x weakness) before moving on.

3.  **The Calculator Engine:** With the type chart complete, we implemented the official stat and damage formulas. This involved a major refactoring of our Rust data structures to be more accurate (introducing `Stat` structs for Base/EV/IV components) and again using unit tests to verify our math for STAB and Critical Hits.

4.  **Building the UI:** We then pivoted to the frontend, building a dynamic UI with HTML and JavaScript. We implemented a searchable Pokémon selector, fetched data from the live PokéAPI, and dynamically updated the page with sprites, types, and stats.

5.  **Full Integration:** The final step was to connect the two halves. We wired the dynamic frontend to the powerful Rust backend, passing the complete, user-configured Pokémon data to our Wasm functions to perform the final calculation.

## Obstacles & Debugging

Throughout the project, we encountered and solved several real-world bugs. This was a critical part of the learning process.

*   **The `move` Keyword:** We learned that `move` is a reserved keyword in Rust. Our code failed to compile when we used it as a parameter name. The Rust compiler's clear error messages helped us quickly diagnose this and rename the parameter to `used_move`.

*   **Stale Wasm Builds:** We encountered a frustrating bug where our UI was not reflecting new features (like STAB) even though our Rust tests were passing. This taught us a valuable lesson about compiled code: the browser was using a cached, outdated Wasm file. We learned to perform a **clean build** (by deleting the `target` and `pkg` directories) to force the browser to load the latest version. This powerful debugging technique was used again to solve our final bug.

*   **The Missing `Stat` Export:** We saw a `SyntaxError` where the `Stat` struct couldn't be imported into JavaScript. This was another subtle build issue. The compiler wasn't correctly updating the JavaScript "glue" code. The clean build process fixed this, reinforcing its importance.

*   **Incorrect Test Assertions:** At one point, our tests failed not because the code was wrong, but because our *expected values* in the test itself were wrong. We had made a mistake in our manual damage calculation. This was a great lesson in how unit tests force us to be precise and double-check our own understanding.
