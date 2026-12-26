# Contributing to WinSetly

Thanks for helping. A few ground rules keep the project clean and fast:

- **Small, complete changes.** Prefer the smallest change that fully solves
  the problem. No speculative abstraction, no new dependency without a
  clear reason.
- **English** for code, comments, commit messages and issues.
  Documentation is bilingual: `docs/en/` and `docs/fa/` mirror each other,
  and the README has an English and a Persian version. If you change one
  language, update the other or note it in the pull request.
- **Tests.** Non-trivial logic in `winsetly-core` needs unit tests.
  Deployment code erases disks; treat validation as a feature.
- **Safety rules that never bend:** passwords are never stored in profiles
  or logs; non-target partitions are never touched; no activation bypass
  or KMS emulation code — activation only points Windows at licensing the
  operator already owns.
- **Before you push:**

  ```sh
  cargo fmt --all
  cargo clippy --workspace --exclude winsetly-agent --all-targets -- -D warnings
  cargo test --workspace --exclude winsetly-agent
  ```

- The WinPE agent (`winsetly-agent`) is built separately for Windows; see
  `docs/en/getting-started.md`.

By contributing, you agree that your contribution is licensed under the
WinSetly Source-Available License (see `LICENSE`).
