# shamir_rust

NOTE: This is a modification of the implementation that can be found in `main` branch. Here, custom lightweight implementation of SSS is used (based on GF(256) instead of `shamir_secret_sharing` and `num-bigint` crates). Implementation has been changed to reduce a size of the binary.

The repo takes a Rust implementation of Shamir Secret Sharing over Finite Field and exposes it as WASM library. 
Next it showcases the usage using simple HTML page.

Components:
1. ```src/lib``` - Rust implementation
2. ```tests``` - Rust integration tests
3. ```index.html``` - simple HTML page that demos the usage.


# how to run

1. Clone the repo
2. Prepare your environment according to the description on this page: https://rustwasm.github.io/book/game-of-life/setup.html
3. Build the wasm library: ```wasm-pack build --release --target web```
4. Optionally:
    1. Run Rust tests: ```cargo test```
    2. Run wasm tests" ```wasm-pack test --node```
5. Run HTTP server: ```python3 -m http.server```
6. Go to ```http://localhost:8000```


## WASM size

NOTE: The size decreased from 99KB (main branch) to 74KB (new implementation).
The biggest contributor to the size is currently crate with random number generator.





