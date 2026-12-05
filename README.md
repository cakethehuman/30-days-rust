# 30-Days-Rust

A 30-day journey to learn Rust, explore systems programming, build backend applications, work with Tauri 2, and implement machine learning algorithms from scratch.

## Learning Goals

- Understand Rust fundamentals, ownership, borrowing, and memory management.
- Learn error handling, traits, generics, and Rust's type system.
- Explore asynchronous programming and concurrency.
- Understand backend development and API communication.
- Learn desktop application development with Tauri 2.
- Implement Linear Regression and Logistic Regression from scratch using Rust.

## Study Schedule

- **Duration:** December 5, 2026 – January 3, 2027
- **Weekdays:** 45–60 minutes
- **Saturday:** 1–2 hours
- **Sunday:** Around 1 hour

---

## Week 1 — Rust Fundamentals

**December 5–11, 2026**

Focus on understanding Rust syntax, memory management, and its core programming concepts.

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 01 | Dec 5 | Cargo, variables, mutability, data types, functions, and control flow | |
| 02 | Dec 6 | Ownership, borrowing, references, move, Copy, and Clone | |
| 03 | Dec 7 | Structs, enums, pattern matching, Option, and Result | |
| 04 | Dec 8 | Collections, Vec, HashMap, iterators, and closures | |
| 05 | Dec 9 | Traits, generics, and basic lifetimes | |
| 06 | Dec 10 | Modules, crates, error handling, and unit testing | |
| 07 | Dec 11 | Review Week 1 and build a small CLI application | |

**Weekly Milestone:** Build a functional CLI application while understanding Rust's ownership and borrowing system.

## Week 2 — Intermediate Rust and Backend Fundamentals

**December 12–18, 2026**

Focus on memory management, concurrency, asynchronous programming, and communicating with external services.

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 08 | Dec 12 | Stack, heap, Box, Rc, and Arc | |
| 09 | Dec 13 | Threads, concurrency, Mutex, and RwLock | |
| 10 | Dec 14 | Asynchronous programming, Futures, and Tokio | |
| 11 | Dec 15 | Serialization and deserialization with Serde and JSON | |
| 12 | Dec 16 | HTTP requests, REST APIs, and Reqwest | |
| 13 | Dec 17 | SQL, SQLite, and database integration with SQLx | |
| 14 | Dec 18 | Error handling, logging, testing, and building a small backend service | |

**Weekly Milestone:** Build a basic Rust backend service that can communicate with APIs and databases.

## Week 3 — Tauri 2 and Desktop Development

**December 19–25, 2026**

Focus on learning Tauri 2 architecture and connecting Rust backend functionality with a frontend application.

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 15 | Dec 19 | Tauri 2 architecture, installation, and project structure | |
| 16 | Dec 20 | Tauri commands and frontend-to-Rust communication (IPC) | |
| 17 | Dec 21 | State management and managing application data | |
| 18 | Dec 22 | Events, asynchronous commands, and background operations | |
| 19 | Dec 23 | Filesystem access, paths, and application configuration | |
| 20 | Dec 24 | Security, permissions, capabilities, and Tauri plugins | |
| 21 | Dec 25 | Review and build a functional desktop application prototype | |

**Weekly Milestone:** Build a basic desktop application using Tauri 2, with Rust handling backend operations.

## Week 4 — Machine Learning with Rust

**December 26, 2026 – January 3, 2027**

Focus on implementing machine learning algorithms from scratch using Rust. The main goal is to understand the mathematics and translate the algorithms into working Rust code.

### Part 1 — Linear Regression

**December 26–28 (3 Days)**

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 22 | Dec 26 | Linear Regression fundamentals, hypothesis function, weights, bias, and Mean Squared Error | |
| 23 | Dec 27 | Gradient Descent, derivatives, learning rate, and parameter updates | |
| 24 | Dec 28 | Model evaluation, convergence, feature scaling, and completing Linear Regression | |

**Milestone:** Implement Linear Regression from scratch, including training, prediction, and evaluation.

### Part 2 — Logistic Regression

**December 29 – January 1 (4 Days)**

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 25 | Dec 29 | Logistic Regression fundamentals, sigmoid function, probability prediction, and decision boundaries | |
| 26 | Dec 30 | Binary Cross-Entropy, gradients, and Gradient Descent | |
| 27 | Dec 31 | Classification thresholds, confusion matrix, precision, recall, and F1-score | |
| 28 | Jan 1 | Feature scaling, regularization, model testing, and completing Logistic Regression | |

**Milestone:** Implement Logistic Regression from scratch, including training, prediction, and classification evaluation.

### Final Review and Comparison

**January 2–3 (2 Days)**

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 29 | Jan 2 | Refactoring, testing, benchmarking, and organizing both algorithms into a reusable Rust ML library | |
| 30 | Jan 3 | Compare Rust and Python implementations, evaluate performance, and review the 30-day journey | |

**Final Milestone:** Complete both Linear Regression and Logistic Regression implementations in Rust and compare their results with Python implementations.

---

## Machine Learning Implementation Goals

| Component | Linear Regression | Logistic Regression |
|---|---|---|
| Prediction | Linear function | Sigmoid function |
| Loss Function | Mean Squared Error | Binary Cross-Entropy |
| Optimization | Gradient Descent | Gradient Descent |
| Training | Weight and bias updates | Weight and bias updates |
| Evaluation | MSE, RMSE, R² | Accuracy, Precision, Recall, F1 |
| Additional | Feature scaling | Decision threshold and regularization |

**Implementation Principles:**

1. Implement algorithms from scratch without ML frameworks.
2. Understand the mathematical derivations before coding.
3. Use Rust vectors and numerical operations.
4. Compare results against Python implementations.
5. Benchmark performance using equivalent datasets and conditions.
6. Focus on correctness before optimization.

---

## Learning Resources

| Resource | Description | Link |
|---|---|---|
| The Rust Book | Official Rust programming guide | [Read](https://doc.rust-lang.org/book/) |
| Rustlings | Hands-on Rust exercises | [GitHub](https://github.com/rust-lang/rustlings) |
| Tokio Tutorial | Asynchronous programming | [Read](https://tokio.rs/tokio/tutorial) |
| Tauri 2 Documentation | Desktop application development | [Read](https://v2.tauri.app/) |
| Reqwest | HTTP client library | [Docs](https://docs.rs/reqwest/latest/reqwest/) |
| SQLx | Asynchronous SQL toolkit | [Docs](https://docs.rs/sqlx/latest/sqlx/) |

---

## Learning Principles

- Write code independently instead of relying entirely on tutorials.
- Understand compiler errors rather than blindly fixing them.
- Prioritize ownership and borrowing before advanced Rust concepts.
- Use Rust to explore systems programming, backend development, and performance.
- Keep Python as the primary language for machine learning experimentation.
- Treat this roadmap as a learning guide, not a competition.

**30 Days. One Language. A Lot of Learning.**
