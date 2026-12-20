# 🦀 Rust Programming Language — Complete Learning Roadmap

<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust" alt="Rust" />
  <img src="https://img.shields.io/badge/Level-Beginner%20→%20Professional-blue?style=for-the-badge" alt="Level" />
  <img src="https://img.shields.io/badge/Target-Durgam%20Backend-success?style=for-the-badge" alt="Target" />
  <img src="https://img.shields.io/badge/Steps-55-purple?style=for-the-badge" alt="Steps" />
</p>
 
**Goal:** Beginner → Intermediate → Advanced → Professional Backend Development
 
**Target Project:** Durgam Backend
**Language:** Rust
**Learning Style:** Concept → Practice → Mini Project → Next Stage
**Installation:** Already completed. No installation instructions included.
 
---
 
## 📖 এই README কীভাবে ব্যবহার করবে
 
- প্রতিটি **Step**-এর নিচে অনেকগুলো টপিক আছে। যেকোনো টপিকে **ক্লিক** করলে তার সহজ ব্যাখ্যা (এবং দরকারে কোড উদাহরণ) খুলে যাবে।
- 🆕 চিহ্নওয়ালা টপিকগুলো রিভিউয়ের সময় নতুন যোগ করা হয়েছে। বাকি সব মূল রোডম্যাপের টপিক।
- Phase ও Step ক্রমানুসারে এগোও। প্রতিটি Phase-এর শেষে একটি Completion Project আছে, ওটা শেষ না করে পরের Phase-এ যেও না।
- কোথাও আটকে গেলে নিচের **Official Learning Resources** থেকে সংশ্লিষ্ট বই বা ডকুমেন্টেশন দেখো।
 
 
## 🗺️ Roadmap at a Glance
 
| Phase | Steps | বিষয় |
|---|---|---|
| [PHASE 01](#phase-01--rust-fundamentals) | 01–07 | Rust Fundamentals |
| [PHASE 02](#phase-02--rust-data-structures) | 08–13 | Rust Data Structures |
| [PHASE 03](#phase-03--ownership-borrowing--memory-management) | 14–17 | Ownership, Borrowing & Memory Management |
| [PHASE 04](#phase-04--collections--error-handling) | 18–21 | Collections & Error Handling |
| [PHASE 05](#phase-05--professional-rust-programming) | 22–29 | Professional Rust Programming |
| [PHASE 06](#phase-06--concurrency--asynchronous-rust) | 30–32 | Concurrency & Asynchronous Rust |
| [PHASE 07](#phase-07--professional-developer-tools--ecosystem) | 33–36 | Professional Developer Tools & Ecosystem |
| [PHASE 08](#phase-08--backend-development-with-rust) | 37–44 | Backend Development with Rust |
| [PHASE 09](#phase-09--durgam-backend-development) | 45–49 | Durgam Backend Development |
| [PHASE 10](#phase-10--bonus-ecosystem--beyond) | 50–55 | Bonus: Ecosystem & Beyond |
 
---
 
## 📑 সূচিপত্র (Table of Contents)
 
- **[PHASE 01 — Rust Fundamentals](#phase-01--rust-fundamentals)**
  - [Step 01 — Variables & Mutability](#step-01--variables--mutability)
  - [Step 02 — Data Types](#step-02--data-types)
  - [Step 03 — Strings](#step-03--strings)
  - [Step 04 — Operators](#step-04--operators)
  - [Step 05 — Conditional Statements](#step-05--conditional-statements)
  - [Step 06 — Loops](#step-06--loops)
  - [Step 07 — Functions](#step-07--functions)
- **[PHASE 02 — Rust Data Structures](#phase-02--rust-data-structures)**
  - [Step 08 — Tuples](#step-08--tuples)
  - [Step 09 — Arrays](#step-09--arrays)
  - [Step 10 — Vectors](#step-10--vectors)
  - [Step 11 — Structs](#step-11--structs)
  - [Step 12 — Enums](#step-12--enums)
  - [Step 13 — Pattern Matching](#step-13--pattern-matching)
- **[PHASE 03 — Ownership, Borrowing & Memory Management](#phase-03--ownership-borrowing--memory-management)**
  - [Step 14 — Understanding Ownership](#step-14--understanding-ownership)
  - [Step 15 — References & Borrowing](#step-15--references--borrowing)
  - [Step 16 — Slices](#step-16--slices)
  - [Step 17 — Lifetimes](#step-17--lifetimes)
- **[PHASE 04 — Collections & Error Handling](#phase-04--collections--error-handling)**
  - [Step 18 — Standard Collections](#step-18--standard-collections)
  - [Step 19 — Error Handling](#step-19--error-handling)
  - [Step 20 — Modules & Packages](#step-20--modules--packages)
  - [Step 21 — Macros](#step-21--macros)
- **[PHASE 05 — Professional Rust Programming](#phase-05--professional-rust-programming)**
  - [Step 22 — Generics](#step-22--generics)
  - [Step 23 — Traits](#step-23--traits)
  - [Step 24 — Advanced Lifetimes](#step-24--advanced-lifetimes)
  - [Step 25 — Closures](#step-25--closures)
  - [Step 26 — Iterators](#step-26--iterators)
  - [Step 27 — Smart Pointers](#step-27--smart-pointers)
  - [Step 28 — Testing](#step-28--testing)
  - [Step 29 — Documentation](#step-29--documentation)
- **[PHASE 06 — Concurrency & Asynchronous Rust](#phase-06--concurrency--asynchronous-rust)**
  - [Step 30 — Concurrency](#step-30--concurrency)
  - [Step 31 — Asynchronous Programming](#step-31--asynchronous-programming)
  - [Step 32 — Advanced Concurrency](#step-32--advanced-concurrency)
- **[PHASE 07 — Professional Developer Tools & Ecosystem](#phase-07--professional-developer-tools--ecosystem)**
  - [Step 33 — Cargo Advanced](#step-33--cargo-advanced)
  - [Step 34 — Code Quality](#step-34--code-quality)
  - [Step 35 — Performance](#step-35--performance)
  - [Step 36 — Advanced Rust](#step-36--advanced-rust)
- **[PHASE 08 — Backend Development with Rust](#phase-08--backend-development-with-rust)**
  - [Step 37 — Backend Fundamentals](#step-37--backend-fundamentals)
  - [Step 38 — Essential Rust Backend Libraries](#step-38--essential-rust-backend-libraries)
  - [Step 39 — Axum Framework](#step-39--axum-framework)
  - [Step 40 — Database](#step-40--database)
  - [Step 41 — Authentication & Authorization](#step-41--authentication--authorization)
  - [Step 42 — Backend Architecture](#step-42--backend-architecture)
  - [Step 43 — Security](#step-43--security)
  - [Step 44 — Production Engineering](#step-44--production-engineering)
- **[PHASE 09 — Durgam Backend Development](#phase-09--durgam-backend-development)**
  - [Step 45 — Project Foundation](#step-45--project-foundation)
  - [Step 46 — Identity System](#step-46--identity-system)
  - [Step 47 — Chat Backend](#step-47--chat-backend)
  - [Step 48 — Security & Reliability](#step-48--security--reliability)
  - [Step 49 — Production Readiness](#step-49--production-readiness)
- **[PHASE 10 — Bonus: Ecosystem & Beyond](#phase-10--bonus-ecosystem--beyond)**
  - [Step 50 — Everyday Crates](#step-50--everyday-crates)
  - [Step 51 — gRPC & Protocol Buffers](#step-51--grpc--protocol-buffers)
  - [Step 52 — Redis, Brokers & Real-time Scale](#step-52--redis-brokers--real-time-scale)
  - [Step 53 — Cryptography Crates in Practice](#step-53--cryptography-crates-in-practice)
  - [Step 54 — WebAssembly, Native Bindings & Other Domains](#step-54--webassembly-native-bindings--other-domains)
  - [Step 55 — Open Source, Community & Career](#step-55--open-source-community--career)
 
---
 
## PHASE 01 — Rust Fundamentals
 
প্রথমে Rust-এর Basic Syntax এবং Programming Structure বুঝতে হবে।
 
### Step 01 — Variables & Mutability
 
<details>
<summary><code>let</code> — Variable declaration</summary>
 
`let` দিয়ে নতুন ভ্যারিয়েবল তৈরি হয়। Rust-এ ভ্যারিয়েবল ডিফল্টভাবে পরিবর্তন করা যায় না।
 
```rust
let name = "Robin";
```
 
</details>
 
<details>
<summary><code>mut</code> — Mutable variables</summary>
 
`mut` লিখলে ভ্যারিয়েবলের মান পরে বদলানো যায়।
 
```rust
let mut age = 20;
age = 21;
```
 
</details>
 
<details>
<summary>Immutable vs Mutable</summary>
 
Immutable মান একবার সেট করলে আর বদলানো যায় না (বদলাতে গেলে compile error)। Mutable-এ `mut` থাকে বলে বদলানো যায়। এতে কোড নিরাপদ থাকে।
 
</details>
 
<details>
<summary>Constants (<code>const</code>)</summary>
 
`const` সবসময় immutable, টাইপ লিখে দিতে হয় এবং মান compile-time-এই জানা থাকতে হয়।
 
```rust
const MAX_USERS: u32 = 100;
```
 
</details>
 
<details>
<summary>Shadowing</summary>
 
একই নামে নতুন `let` লিখে আগের ভ্যারিয়েবলকে "ঢেকে" দেওয়া। এতে টাইপও বদলানো যায়।
 
```rust
let x = 5;
let x = x * 2; // এখন x = 10
```
 
</details>
 
<details>
<summary>Variable scope</summary>
 
ভ্যারিয়েবল শুধু যে `{ }` ব্লকে তৈরি হয় সেখানেই বেঁচে থাকে, ব্লক শেষ হলে মুছে যায়।
 
</details>
 
<details>
<summary>Naming conventions</summary>
 
ভ্যারিয়েবল ও ফাংশনে `snake_case`, struct/enum-এ `PascalCase`, constant-এ `SCREAMING_SNAKE_CASE` ব্যবহার করা হয়।
 
</details>
 
<details>
<summary>🆕 Hello World ও <code>main</code> function</summary>
 
প্রতিটি Rust প্রোগ্রাম `fn main()` থেকে শুরু হয়।
 
```rust
fn main() {
    println!("Hello, Rust!");
}
```
 
</details>
 
<details>
<summary>🆕 Cargo basics (<code>cargo new</code>, <code>run</code>, <code>build</code>, <code>check</code>)</summary>
 
`cargo new` প্রজেক্ট বানায়, `cargo run` চালায়, `cargo build` কম্পাইল করে, `cargo check` দ্রুত error চেক করে।
 
</details>
 
<details>
<summary>🆕 Comments (<code>//</code>, <code>/<i> </i>/</code>, <code>///</code>)</summary>
 
কোডে নোট লেখার নিয়ম। `///` হলো documentation comment।
 
</details>
 
<details>
<summary>🆕 Unused variable ও <code>_</code> prefix</summary>
 
ভ্যারিয়েবল ব্যবহার না করলে warning আসে। নামের আগে `_` দিলে (`_x`) warning আসে না।
 
</details>
 
<details>
<summary>🆕 <code>println!</code> basics (<code>{}</code> ও <code>{:?}</code>)</summary>
 
`{}` সাধারণ আউটপুট, `{:?}` Debug আউটপুট।
 
```rust
println!("{} is {}", name, age);
```
 
</details>
 
**Practice:**
 
- নিজের নাম, বয়স, ইমেইল সংরক্ষণ।
- Variable update করার চেষ্টা।
- Mutable ও Immutable-এর পার্থক্য পরীক্ষা।
 
### Step 02 — Data Types
 
<details>
<summary>Integer (<code>i8</code>, <code>i16</code>, <code>i32</code>, <code>i64</code>, <code>u32</code>, <code>u64</code>)</summary>
 
`i` মানে signed (ঋণাত্মক হতে পারে), `u` মানে unsigned (শুধু ০ বা ধনাত্মক)। সংখ্যাটা বিট বোঝায়। ডিফল্ট টাইপ `i32`।
 
</details>
 
<details>
<summary>Floating Point (<code>f32</code>, <code>f64</code>)</summary>
 
দশমিক সংখ্যার টাইপ। ডিফল্ট `f64`।
 
</details>
 
<details>
<summary>Boolean (<code>bool</code>)</summary>
 
শুধু `true` অথবা `false`।
 
</details>
 
<details>
<summary>Character (<code>char</code>)</summary>
 
একটি Unicode অক্ষর, single quote-এ লেখা হয় (`'a'`, `'ব'`)।
 
</details>
 
<details>
<summary>Type annotations</summary>
 
টাইপ নিজে লিখে দেওয়া।
 
```rust
let age: u32 = 25;
```
 
</details>
 
<details>
<summary>Type inference</summary>
 
কম্পাইলার মান দেখে নিজেই টাইপ বুঝে নেয়।
 
```rust
let x = 10; // i32
```
 
</details>
 
<details>
<summary>Type conversion</summary>
 
এক টাইপ থেকে আরেক টাইপে নেওয়া। Rust নিজে থেকে করে না, `as` বা `From`/`Into` দিয়ে করতে হয়।
 
</details>
 
<details>
<summary>Numeric operations</summary>
 
যোগ, বিয়োগ, গুণ, ভাগ, `%` (remainder) এবং `pow()`, `abs()`, `sqrt()` ইত্যাদি method।
 
</details>
 
<details>
<summary>🆕 <code>usize</code> / <code>isize</code></summary>
 
মেশিনের আর্কিটেকচার (32/64-bit) অনুযায়ী সাইজ। array/vector-এর index-এ `usize` লাগে।
 
</details>
 
<details>
<summary>🆕 <code>i128</code> / <code>u128</code></summary>
 
খুব বড় সংখ্যার জন্য।
 
</details>
 
<details>
<summary>🆕 Integer overflow</summary>
 
সীমার বাইরে গেলে debug-এ panic হয়। নিরাপদে করতে `checked_add`, `wrapping_add`, `saturating_add` আছে।
 
</details>
 
<details>
<summary>🆕 <code>as</code> casting</summary>
 
 
 
```rust
let x = 3.9_f64 as i32; // 3
```
 
</details>
 
<details>
<summary>🆕 <code>parse()</code> দিয়ে String থেকে number</summary>
 
 
 
```rust
let n: i32 = "42".parse().unwrap();
```
 
</details>
 
<details>
<summary>🆕 Unit type <code>()</code></summary>
 
"কিছু নেই" বোঝানোর মান। কিছু return না করা ফাংশন `()` return করে।
 
</details>
 
**Practice:**
 
- Calculator
- Temperature converter
- Age calculator
 
### Step 03 — Strings
 
<details>
<summary><code>String</code></summary>
 
Heap-এ থাকা, বাড়তে-কমতে পারে এমন owned টেক্সট।
 
</details>
 
<details>
<summary><code>&amp;str</code></summary>
 
টেক্সটের borrowed অংশ (string slice)। সাধারণত পড়ার জন্য ব্যবহার হয়।
 
</details>
 
<details>
<summary>String literals</summary>
 
কোডে সরাসরি লেখা `"hello"`। এগুলো আসলে `&'static str`।
 
</details>
 
<details>
<summary>String creation</summary>
 
 
 
```rust
let a = String::from("hi");
let b = "hi".to_string();
```
 
</details>
 
<details>
<summary>String concatenation</summary>
 
`+` অপারেটর বা `push_str()` দিয়ে জোড়া লাগানো।
 
```rust
let s = a + &b;
```
 
</details>
 
<details>
<summary>String formatting (<code>format!</code>)</summary>
 
`println!`-এর মতোই, কিন্তু `String` return করে।
 
```rust
let full = format!("{} {}", first, last);
```
 
</details>
 
<details>
<summary>String methods</summary>
 
`len()`, `trim()`, `split()`, `contains()`, `replace()`, `to_uppercase()` ইত্যাদি।
 
</details>
 
<details>
<summary>UTF-8 basics</summary>
 
Rust-এর String সবসময় UTF-8। বাংলা অক্ষর একাধিক বাইট নেয়, তাই `len()` বাইট সংখ্যা দেয়, অক্ষর সংখ্যা নয়।
 
</details>
 
<details>
<summary>🆕 <code>String</code> বনাম <code>&amp;str</code> কখন কোনটা</summary>
 
ফাংশনের parameter-এ সাধারণত `&str` নাও। ডেটার মালিকানা রাখতে হলে `String` নাও।
 
</details>
 
<details>
<summary>🆕 <code>chars()</code> ও <code>bytes()</code></summary>
 
অক্ষর অথবা বাইট ধরে ঘুরে দেখা।
 
```rust
for c in "রবিন".chars() { println!("{}", c); }
```
 
</details>
 
<details>
<summary>🆕 String-এ <code>s[0]</code> কেন চলে না</summary>
 
UTF-8-এ এক অক্ষর একাধিক বাইট নেয়, তাই index করা নিরাপদ নয়। `chars()` বা slice ব্যবহার করতে হয়।
 
</details>
 
<details>
<summary>🆕 <code>push</code> / <code>push_str</code> / <code>trim</code> / <code>split</code></summary>
 
সবচেয়ে বেশি ব্যবহৃত String method।
 
</details>
 
**Practice:**
 
- Full name generator
- Text formatter
- Username validator
 
### Step 04 — Operators
 
<details>
<summary>Arithmetic operators</summary>
 
`+`, `-`, `*`, `/`, `%`।
 
</details>
 
<details>
<summary>Comparison operators</summary>
 
`==`, `!=`, `<`, `>`, `<=`, `>=`। ফলাফল `bool`।
 
</details>
 
<details>
<summary>Logical operators</summary>
 
`&&` (এবং), `||` (অথবা), `!` (না)।
 
</details>
 
<details>
<summary>Assignment operators</summary>
 
`=` দিয়ে মান বসানো।
 
</details>
 
<details>
<summary>Compound assignment</summary>
 
`+=`, `-=`, `*=`, `/=` ইত্যাদি।
 
```rust
count += 1;
```
 
</details>
 
<details>
<summary>Operator precedence</summary>
 
কোন অপারেটর আগে কাজ করবে তার ক্রম। সন্দেহ হলে `( )` ব্যবহার করো।
 
</details>
 
<details>
<summary>🆕 Bitwise operators (<code>&amp;</code>, <code>|</code>, <code>^</code>, <code>&lt;&lt;</code>, <code>&gt;&gt;</code>)</summary>
 
বিট লেভেলে কাজ করে। পরে crypto ও flags-এ কাজে লাগে।
 
</details>
 
<details>
<summary>🆕 Short-circuit evaluation</summary>
 
`a && b`-তে `a` false হলে `b` আর চেক হয় না।
 
</details>
 
<details>
<summary>🆕 Integer division-এর সতর্কতা</summary>
 
`7 / 2` = `3` (দশমিক বাদ)। দশমিক চাইলে `f64` ব্যবহার করো। শূন্য দিয়ে integer ভাগ করলে panic।
 
</details>
 
### Step 05 — Conditional Statements
 
<details>
<summary><code>if</code></summary>
 
শর্ত সত্য হলে ব্লক চলে।
 
```rust
if age >= 18 {
    println!("adult");
}
```
 
</details>
 
<details>
<summary><code>else</code></summary>
 
শর্ত মিথ্যা হলে বিকল্প ব্লক।
 
</details>
 
<details>
<summary><code>else if</code></summary>
 
একাধিক শর্ত পরপর চেক করা।
 
</details>
 
<details>
<summary>Nested conditions</summary>
 
একটি `if`-এর ভেতরে আরেকটি `if`।
 
</details>
 
<details>
<summary><code>if</code> as an expression</summary>
 
Rust-এ `if` মান return করে (ternary-র বিকল্প)।
 
```rust
let label = if ok { "yes" } else { "no" };
```
 
</details>
 
<details>
<summary><code>match</code> introduction</summary>
 
একটি মানকে একাধিক pattern-এর সাথে মেলানো। সব সম্ভাবনা কভার করতে হয়।
 
</details>
 
<details>
<summary>🆕 শর্ত অবশ্যই <code>bool</code> হতে হবে</summary>
 
JavaScript-এর মতো "truthy/falsy" নেই। `if 1 {}` লেখা যাবে না।
 
</details>
 
<details>
<summary>🆕 <code>if</code> ও <code>else</code> দুই শাখার টাইপ একই হতে হবে</summary>
 
expression হিসেবে ব্যবহার করলে দুই দিকেই একই টাইপের মান লাগে।
 
</details>
 
**Practice:**
 
- Login condition checker
- Grading system
- Age verification
 
### Step 06 — Loops
 
<details>
<summary><code>loop</code></summary>
 
অসীম লুপ, `break` না করা পর্যন্ত চলে। `break` দিয়ে মানও return করা যায়।
 
</details>
 
<details>
<summary><code>while</code></summary>
 
শর্ত সত্য থাকা পর্যন্ত চলে।
 
</details>
 
<details>
<summary><code>for</code></summary>
 
range বা collection-এর প্রতিটি আইটেমের উপর ঘোরে। সবচেয়ে বেশি ব্যবহৃত লুপ।
 
```rust
for i in 0..5 {
    println!("{}", i);
}
```
 
</details>
 
<details>
<summary><code>break</code></summary>
 
লুপ থামিয়ে দেয়।
 
</details>
 
<details>
<summary><code>continue</code></summary>
 
বর্তমান ধাপ বাদ দিয়ে পরের ধাপে যায়।
 
</details>
 
<details>
<summary>Loop labels</summary>
 
নেস্টেড লুপে বাইরের লুপ নিয়ন্ত্রণ করতে লেবেল দেওয়া।
 
```rust
'outer: for i in 0..3 {
    for j in 0..3 {
        if j == 1 { break 'outer; }
    }
}
```
 
</details>
 
<details>
<summary>Ranges (<code>1..10</code>, <code>1..=10</code>)</summary>
 
`1..10` মানে ১ থেকে ৯, `1..=10` মানে ১ থেকে ১০।
 
</details>
 
<details>
<summary>🆕 <code>while let</code></summary>
 
pattern মিললে লুপ চলতে থাকে (যেমন `Option` শেষ না হওয়া পর্যন্ত)।
 
</details>
 
<details>
<summary>🆕 <code>.iter().enumerate()</code></summary>
 
index ও মান একসাথে পেতে।
 
```rust
for (i, v) in list.iter().enumerate() { }
```
 
</details>
 
<details>
<summary>🆕 <code>.rev()</code> ও <code>.step_by()</code></summary>
 
উল্টো দিকে বা লাফ দিয়ে ঘোরা।
 
```rust
for i in (0..10).rev().step_by(2) { }
```
 
</details>
 
<details>
<summary>🆕 <code>loop</code> থেকে মান return</summary>
 
 
 
```rust
let n = loop { break 42; };
```
 
</details>
 
**Practice:**
 
- Number counter
- Multiplication table
- Number guessing game
 
### Step 07 — Functions
 
<details>
<summary>Function declaration</summary>
 
`fn` দিয়ে ফাংশন তৈরি।
 
```rust
fn greet() {
    println!("hi");
}
```
 
</details>
 
<details>
<summary>Parameters</summary>
 
ফাংশনে ইনপুট। টাইপ লিখে দিতে হয়।
 
```rust
fn add(a: i32, b: i32) -> i32 { a + b }
```
 
</details>
 
<details>
<summary>Return types</summary>
 
`->` এর পরে return টাইপ লেখা হয়।
 
</details>
 
<details>
<summary>Return expressions</summary>
 
শেষ লাইনে `;` না দিলে সেই মানই return হয়।
 
</details>
 
<details>
<summary>Statements vs Expressions</summary>
 
Statement কাজ করে কিন্তু মান দেয় না (`let x = 1;`)। Expression মান তৈরি করে (`1 + 2`)।
 
</details>
 
<details>
<summary>Function scope</summary>
 
ফাংশনের ভেতরের ভ্যারিয়েবল ফাংশনের বাইরে পাওয়া যায় না।
 
</details>
 
<details>
<summary>Multiple parameters</summary>
 
কমা দিয়ে একাধিক parameter।
 
</details>
 
<details>
<summary>Nested functions</summary>
 
ফাংশনের ভেতরে আরেকটি ফাংশন।
 
</details>
 
<details>
<summary>🆕 Early <code>return</code></summary>
 
ফাংশনের মাঝপথেই `return` দিয়ে বের হয়ে যাওয়া।
 
</details>
 
<details>
<summary>🆕 Unit return (<code>()</code>)</summary>
 
কিছু return না করলে আসলে `()` return হয়।
 
</details>
 
<details>
<summary>🆕 Recursion</summary>
 
ফাংশন নিজেকেই কল করা (যেমন factorial)। গভীর recursion-এ stack overflow হতে পারে।
 
</details>
 
<details>
<summary>🆕 Function pointers (<code>fn</code> type)</summary>
 
ফাংশনকে ভ্যারিয়েবল বা parameter হিসেবে পাঠানো।
 
```rust
fn apply(f: fn(i32) -> i32, x: i32) -> i32 { f(x) }
```
 
</details>
 
<details>
<summary>🆕 Never type (<code>!</code>)</summary>
 
যে ফাংশন কখনো ফেরে না (যেমন `panic!`)।
 
</details>
 
**Practice:**
 
- Calculator using functions
- Reusable validation functions
- Temperature conversion functions
- 🆕 FizzBuzz, Fibonacci, Prime checker
 
> **Phase 01 Completion Project:**
> Build a command-line calculator using variables, conditions, loops and functions.
 
---
 
## PHASE 02 — Rust Data Structures
 
এখানে JavaScript-এর Object ও Array-এর পরিবর্তে Rust কীভাবে Data Structure পরিচালনা করে তা শিখবে।
 
### Step 08 — Tuples
 
<details>
<summary>Tuple declaration</summary>
 
বিভিন্ন টাইপের মান একসাথে রাখার fixed-size গ্রুপ।
 
```rust
let t = ("Robin", 25, true);
```
 
</details>
 
<details>
<summary>Tuple indexing</summary>
 
`.0`, `.1` দিয়ে মান পাওয়া।
 
```rust
println!("{}", t.0);
```
 
</details>
 
<details>
<summary>Tuple destructuring</summary>
 
tuple ভেঙে আলাদা ভ্যারিয়েবলে নেওয়া।
 
```rust
let (name, age, active) = t;
```
 
</details>
 
<details>
<summary>Returning multiple values</summary>
 
ফাংশন থেকে একসাথে একাধিক মান ফেরত দেওয়া।
 
```rust
fn min_max() -> (i32, i32) { (1, 9) }
```
 
</details>
 
<details>
<summary>🆕 Nested tuples</summary>
 
tuple-এর ভেতরে tuple।
 
</details>
 
<details>
<summary>🆕 Tuple বনাম Struct কখন</summary>
 
কয়েকটা মান দ্রুত গ্রুপ করতে tuple, নাম দিয়ে বোঝাতে চাইলে struct।
 
</details>
 
<details>
<summary>🆕 Tuple-এর Debug print</summary>
 
 
 
```rust
println!("{:?}", t);
```
 
</details>
 
### Step 09 — Arrays
 
<details>
<summary>Array declaration</summary>
 
একই টাইপের মানের তালিকা।
 
```rust
let a = [1, 2, 3];
```
 
</details>
 
<details>
<summary>Fixed-size arrays</summary>
 
সাইজ compile-time-এ ঠিক থাকে, পরে বাড়ানো যায় না।
 
```rust
let a: [i32; 3] = [1, 2, 3];
```
 
</details>
 
<details>
<summary>Array indexing</summary>
 
`a[0]` দিয়ে মান পাওয়া। index শূন্য থেকে শুরু।
 
</details>
 
<details>
<summary>Array iteration</summary>
 
`for x in a.iter()` দিয়ে ঘোরা।
 
</details>
 
<details>
<summary>Array mutation</summary>
 
`let mut a` হলে মান বদলানো যায়।
 
</details>
 
<details>
<summary>Array vs Vector</summary>
 
Array-এর সাইজ ফিক্সড (stack), Vector বাড়তে-কমতে পারে (heap)।
 
</details>
 
<details>
<summary>🆕 <code>[0; 5]</code> syntax</summary>
 
একই মান দিয়ে array ভরা।
 
```rust
let zeros = [0; 5];
```
 
</details>
 
<details>
<summary>🆕 Out-of-bounds panic</summary>
 
সীমার বাইরের index-এ রানটাইমে panic হয়। `get()` ব্যবহার করলে `Option` পাওয়া যায়।
 
</details>
 
<details>
<summary>🆕 2D array</summary>
 
array-এর array।
 
```rust
let grid = [[0; 3]; 3];
```
 
</details>
 
<details>
<summary>🆕 <code>len()</code>, <code>contains()</code>, <code>iter()</code></summary>
 
array-এর সাধারণ method।
 
</details>
 
### Step 10 — Vectors
 
<details>
<summary><code>Vec&lt;T&gt;</code></summary>
 
বাড়তে-কমতে পারে এমন তালিকা (growable array)।
 
</details>
 
<details>
<summary>Vector creation</summary>
 
 
 
```rust
let mut v: Vec<i32> = Vec::new();
let w = vec![1, 2, 3];
```
 
</details>
 
<details>
<summary><code>push()</code></summary>
 
শেষে মান যোগ করা।
 
</details>
 
<details>
<summary><code>pop()</code></summary>
 
শেষ মান সরিয়ে `Option` হিসেবে দেয়।
 
</details>
 
<details>
<summary><code>len()</code></summary>
 
মোট আইটেম সংখ্যা।
 
</details>
 
<details>
<summary><code>get()</code></summary>
 
নিরাপদে index-এর মান নেয়, `Option` return করে।
 
```rust
if let Some(x) = v.get(10) { }
```
 
</details>
 
<details>
<summary>Iteration</summary>
 
`for x in &v` দিয়ে ঘোরা।
 
</details>
 
<details>
<summary>Mutable vectors</summary>
 
`let mut v` লাগে। ঘোরার সময় বদলাতে `for x in &mut v`।
 
</details>
 
<details>
<summary>🆕 <code>insert()</code> ও <code>remove()</code></summary>
 
নির্দিষ্ট index-এ যোগ বা মুছা।
 
</details>
 
<details>
<summary>🆕 <code>extend()</code> ও <code>append()</code></summary>
 
এক vector-এর সাথে আরেকটি জুড়ে দেওয়া।
 
</details>
 
<details>
<summary>🆕 <code>sort()</code>, <code>dedup()</code>, <code>retain()</code></summary>
 
সাজানো, duplicate মোছা, শর্ত মেনে ফিল্টার করা।
 
</details>
 
<details>
<summary>🆕 Capacity ও <code>with_capacity()</code></summary>
 
আগে থেকে জায়গা রাখলে বারবার memory allocate করতে হয় না।
 
</details>
 
<details>
<summary>🆕 Struct/Enum-এর Vec</summary>
 
বাস্তব প্রজেক্টে সবচেয়ে বেশি এভাবেই ডেটা রাখা হয়।
 
```rust
let users: Vec<User> = Vec::new();
```
 
</details>
 
### Step 11 — Structs
 
<details>
<summary>Struct declaration</summary>
 
নিজের কাস্টম টাইপ, নাম দিয়ে field সহ।
 
```rust
struct User {
    name: String,
    age: u32,
}
```
 
</details>
 
<details>
<summary>Struct initialization</summary>
 
 
 
```rust
let u = User { name: String::from("Robin"), age: 25 };
```
 
</details>
 
<details>
<summary>Struct fields</summary>
 
`u.name` দিয়ে field পড়া।
 
</details>
 
<details>
<summary>Mutable structs</summary>
 
`let mut u` হলে field বদলানো যায় (পুরো struct mutable হয়, আলাদা field না)।
 
</details>
 
<details>
<summary>Tuple structs</summary>
 
নামহীন field-এর struct।
 
```rust
struct Point(i32, i32);
```
 
</details>
 
<details>
<summary>Unit-like structs</summary>
 
কোনো field ছাড়া struct। trait implement করতে কাজে লাগে।
 
</details>
 
<details>
<summary>Struct update syntax</summary>
 
বাকি field অন্য struct থেকে নেওয়া।
 
```rust
let b = User { age: 30, ..a };
```
 
</details>
 
<details>
<summary>Methods</summary>
 
`impl` ব্লকে `&self` নিয়ে লেখা ফাংশন।
 
</details>
 
<details>
<summary>Associated functions</summary>
 
`self` ছাড়া ফাংশন, `User::new()`-এর মতো কনস্ট্রাক্টর হিসেবে ব্যবহার হয়।
 
</details>
 
<details>
<summary><code>impl</code> blocks</summary>
 
struct-এর সাথে যুক্ত সব method ও function এখানে লেখা হয়।
 
```rust
impl User {
    fn new(name: String, age: u32) -> Self {
        Self { name, age }
    }
}
```
 
</details>
 
<details>
<summary>🆕 <code>#[derive(Debug)]</code></summary>
 
`{:?}` দিয়ে struct প্রিন্ট করা যায়।
 
</details>
 
<details>
<summary>🆕 <code>#[derive(Clone, PartialEq, Default)]</code></summary>
 
কপি, তুলনা ও ডিফল্ট মান স্বয়ংক্রিয়ভাবে পাওয়া।
 
</details>
 
<details>
<summary>🆕 <code>Self</code> ও field init shorthand</summary>
 
নাম একই হলে `Self { name, age }` লেখা যায়।
 
</details>
 
<details>
<summary>🆕 <code>Display</code> trait implement</summary>
 
নিজের মতো করে `{}` দিয়ে প্রিন্ট করা।
 
</details>
 
<details>
<summary>🆕 Builder pattern</summary>
 
অনেক optional field থাকলে ধাপে ধাপে struct বানানো।
 
</details>
 
<details>
<summary>🆕 Newtype pattern</summary>
 
একটি টাইপকে tuple struct-এ মুড়ে নতুন টাইপ বানানো।
 
```rust
struct UserId(u64);
```
 
</details>
 
**Practice:**
 
- User model
- Product model
- Student management
- Product inventory
 
### Step 12 — Enums
 
<details>
<summary>Enum declaration</summary>
 
কয়েকটি নির্দিষ্ট সম্ভাবনার একটি টাইপ।
 
```rust
enum Status {
    Active,
    Inactive,
}
```
 
</details>
 
<details>
<summary>Enum variants</summary>
 
enum-এর প্রতিটি বিকল্প (`Status::Active`)।
 
</details>
 
<details>
<summary>Data inside enums</summary>
 
variant-এর ভেতরে ডেটা রাখা যায়।
 
```rust
enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
}
```
 
</details>
 
<details>
<summary><code>Option&lt;T&gt;</code></summary>
 
মান থাকতেও পারে, নাও থাকতে পারে। Rust-এ `null` নেই, তার বদলে এটি।
 
</details>
 
<details>
<summary><code>Some</code> and <code>None</code></summary>
 
`Some(x)` মানে মান আছে, `None` মানে নেই।
 
</details>
 
<details>
<summary><code>Result&lt;T, E&gt;</code> introduction</summary>
 
সফল (`Ok`) বা ব্যর্থ (`Err`) ফলাফল বোঝায়।
 
</details>
 
<details>
<summary>Enum with structs</summary>
 
enum variant-এ struct ব্যবহার বা struct-এর field-এ enum ব্যবহার।
 
</details>
 
<details>
<summary>Enum methods</summary>
 
enum-এর জন্যও `impl` ব্লকে method লেখা যায়।
 
</details>
 
<details>
<summary>🆕 <code>Option</code>-এর method (<code>unwrap_or</code>, <code>map</code>, <code>and_then</code>, <code>ok_or</code>)</summary>
 
`match` ছাড়াই সুন্দরভাবে `Option` সামলানো।
 
</details>
 
<details>
<summary>🆕 <code>Result</code>-এর method (<code>map_err</code>, <code>unwrap_or_else</code>)</summary>
 
error রূপান্তর বা ডিফল্ট মান দেওয়া।
 
</details>
 
<details>
<summary>🆕 C-style enum ও discriminant</summary>
 
variant-কে সংখ্যা দেওয়া।
 
```rust
enum Level { Low = 1, High = 10 }
```
 
</details>
 
<details>
<summary>🆕 Recursive enum ও <code>Box</code></summary>
 
নিজেকে ভেতরে রাখতে হলে `Box` লাগে (যেমন linked list, tree)।
 
</details>
 
<details>
<summary>🆕 <code>#[derive]</code> on enums</summary>
 
`Debug`, `Clone`, `PartialEq` ইত্যাদি enum-এও চলে।
 
</details>
 
### Step 13 — Pattern Matching
 
<details>
<summary><code>match</code></summary>
 
সব সম্ভাবনা কভার করতে বাধ্য করে, তাই কোনো কেস ভুলে যাওয়া যায় না।
 
</details>
 
<details>
<summary>Matching enum variants</summary>
 
 
 
```rust
match status {
    Status::Active => println!("on"),
    Status::Inactive => println!("off"),
}
```
 
</details>
 
<details>
<summary>Matching integers and strings</summary>
 
সংখ্যা ও টেক্সটও `match` করা যায়।
 
</details>
 
<details>
<summary>Wildcard (<code>_</code>)</summary>
 
বাকি সব কেসের জন্য catch-all।
 
</details>
 
<details>
<summary><code>if let</code></summary>
 
শুধু একটি pattern নিয়ে আগ্রহী হলে `match`-এর ছোট রূপ।
 
```rust
if let Some(x) = opt { }
```
 
</details>
 
<details>
<summary><code>let else</code></summary>
 
pattern না মিললে ব্লক থেকে বের হয়ে যাওয়া।
 
```rust
let Some(x) = opt else { return; };
```
 
</details>
 
<details>
<summary><code>matches!</code> macro</summary>
 
pattern মেলে কিনা `bool` দেয়।
 
```rust
matches!(status, Status::Active)
```
 
</details>
 
<details>
<summary>🆕 Match guards (<code>if</code>)</summary>
 
pattern-এর সাথে বাড়তি শর্ত।
 
```rust
Some(n) if n > 10 => { }
```
 
</details>
 
<details>
<summary>🆕 Or-pattern (<code>|</code>)</summary>
 
একাধিক pattern একসাথে।
 
```rust
1 | 2 | 3 => { }
```
 
</details>
 
<details>
<summary>🆕 Range pattern</summary>
 
 
 
```rust
1..=5 => { }
```
 
</details>
 
<details>
<summary>🆕 Binding <code>@</code></summary>
 
মিলে যাওয়া মান একটি নামে রাখা।
 
```rust
n @ 1..=9 => { }
```
 
</details>
 
<details>
<summary>🆕 Destructuring struct ও tuple</summary>
 
 
 
```rust
let User { name, age } = user;
```
 
</details>
 
<details>
<summary>🆕 Exhaustiveness checking</summary>
 
কম্পাইলারই নিশ্চিত করে সব কেস কভার হয়েছে কিনা।
 
</details>
 
**Practice:**
 
- 🆕 Traffic-light enum, Shape area calculator
 
> **Phase 02 Completion Project:**
> Build a small Product Management System with structs, enums, vectors and pattern matching.
 
---
 
## PHASE 03 — Ownership, Borrowing & Memory Management
 
এটাই Rust-এর সবচেয়ে গুরুত্বপূর্ণ Phase।
 
এই Phase ভালোভাবে না বুঝে Professional Rust-এ যাওয়া উচিত নয়।
 
### Step 14 — Understanding Ownership
 
<details>
<summary>What is Ownership?</summary>
 
Rust-এর মূল ধারণা। প্রতিটি মানের একজন মালিক (owner) থাকে এবং মালিক scope ছাড়লে মান মুছে যায়। এভাবেই garbage collector ছাড়া memory নিরাপদ থাকে।
 
</details>
 
<details>
<summary>Stack vs Heap</summary>
 
Stack দ্রুত ও ফিক্সড সাইজের ডেটার জায়গা। Heap-এ বাড়তে পারে এমন ডেটা থাকে (যেমন `String`, `Vec`)।
 
</details>
 
<details>
<summary>Ownership rules</summary>
 
(১) প্রতিটি মানের একজন owner, (২) একসময়ে একজনই owner, (৩) owner scope থেকে বের হলে মান drop হয়।
 
</details>
 
<details>
<summary>Move semantics</summary>
 
heap ডেটার মালিকানা অন্য ভ্যারিয়েবলে গেলে আগেরটি অচল হয়ে যায়।
 
```rust
let a = String::from("hi");
let b = a; // a আর ব্যবহার করা যাবে না
```
 
</details>
 
<details>
<summary><code>Copy</code> trait</summary>
 
`i32`, `bool`, `char`-এর মতো ছোট stack টাইপ move না হয়ে কপি হয়ে যায়।
 
</details>
 
<details>
<summary><code>Clone</code></summary>
 
heap ডেটার পুরো কপি বানায়।
 
```rust
let b = a.clone();
```
 
</details>
 
<details>
<summary>Ownership and functions</summary>
 
ফাংশনে মান পাঠালে মালিকানাও ফাংশনের কাছে চলে যায়।
 
</details>
 
<details>
<summary>Ownership and return values</summary>
 
ফাংশন মান return করলে মালিকানা ফেরত আসে।
 
</details>
 
<details>
<summary>🆕 <code>Drop</code> trait</summary>
 
মান মুছে যাওয়ার ঠিক আগে কী করতে হবে তা নির্ধারণ করে (cleanup)।
 
</details>
 
<details>
<summary>🆕 Partial move</summary>
 
struct-এর একটি field move করলে পুরো struct আংশিক অচল হয়।
 
</details>
 
<details>
<summary>🆕 Rust-এ garbage collector কেন নেই</summary>
 
compile-time-এর ownership নিয়মই কাজটি করে, তাই runtime খরচ নেই।
 
</details>
 
### Step 15 — References & Borrowing
 
<details>
<summary>References (<code>&amp;</code>)</summary>
 
মালিকানা না নিয়ে মান ব্যবহার করার "ঠিকানা"।
 
</details>
 
<details>
<summary>Borrowing</summary>
 
মান ধার নিয়ে ব্যবহার করা, মালিকানা নেওয়া ছাড়াই।
 
```rust
fn len(s: &String) -> usize { s.len() }
```
 
</details>
 
<details>
<summary>Mutable references (<code>&amp;mut</code>)</summary>
 
ধার নেওয়া মান বদলানোর অনুমতি।
 
```rust
fn add(v: &mut Vec<i32>) { v.push(1); }
```
 
</details>
 
<details>
<summary>Immutable references</summary>
 
শুধু পড়ার reference। একসাথে অনেকগুলো থাকতে পারে।
 
</details>
 
<details>
<summary>Mutable vs Immutable borrowing</summary>
 
একসাথে হয় অনেক `&`, নয়তো মাত্র একটি `&mut` থাকতে পারে, দুটো একসাথে নয়।
 
</details>
 
<details>
<summary>Reference rules</summary>
 
reference সবসময় valid হতে হবে এবং উপরের নিয়ম মানতে হবে।
 
</details>
 
<details>
<summary>Dangling references</summary>
 
মুছে যাওয়া মানের দিকে তাকিয়ে থাকা reference। Rust compile-time-এই এটা আটকে দেয়।
 
</details>
 
<details>
<summary>Borrow checker</summary>
 
কম্পাইলারের যে অংশ উপরের নিয়মগুলো যাচাই করে।
 
</details>
 
<details>
<summary>🆕 Reborrowing</summary>
 
`&mut` থেকে ছোট সময়ের জন্য আরেকটি reference নেওয়া।
 
</details>
 
<details>
<summary>🆕 NLL (Non-Lexical Lifetimes)</summary>
 
reference শেষবার ব্যবহারের পর আর "জীবিত" ধরা হয় না। তাই অনেক কোড এখন compile হয়।
 
</details>
 
<details>
<summary>🆕 <code>&amp;self</code>, <code>&amp;mut self</code>, <code>self</code></summary>
 
method কীভাবে struct ব্যবহার করবে: ধার নিয়ে পড়বে, ধার নিয়ে বদলাবে, নাকি মালিকানা নেবে।
 
</details>
 
<details>
<summary>🆕 সাধারণ borrow checker error ও সমাধান</summary>
 
"cannot borrow as mutable more than once" ইত্যাদি। scope ছোট করা বা `clone()` দিয়ে সমাধান হয়।
 
</details>
 
### Step 16 — Slices
 
<details>
<summary>String slices</summary>
 
String-এর একটি অংশের reference।
 
```rust
let hello = &s[0..5];
```
 
</details>
 
<details>
<summary>Array slices</summary>
 
array/vector-এর অংশ।
 
```rust
let part = &arr[1..3];
```
 
</details>
 
<details>
<summary>Slice syntax</summary>
 
`&v[start..end]`, `&v[..end]`, `&v[start..]`, `&v[..]`।
 
</details>
 
<details>
<summary>References to slices</summary>
 
`&[T]` ও `&str` ফাংশনের parameter হিসেবে সবচেয়ে নমনীয়।
 
</details>
 
<details>
<summary>Slice memory behavior</summary>
 
slice কপি করে না, শুধু শুরুর ঠিকানা ও দৈর্ঘ্য রাখে।
 
</details>
 
<details>
<summary>🆕 <code>&amp;str</code> আসলে একটি slice</summary>
 
string literal ও `&String` দুটোই `&str` হিসেবে কাজ করে।
 
</details>
 
<details>
<summary>🆕 Char boundary panic</summary>
 
বহু-বাইটের অক্ষরের মাঝখানে কাটলে panic হয়।
 
</details>
 
<details>
<summary>🆕 <code>&amp;mut [T]</code></summary>
 
slice-এর মান বদলানো।
 
</details>
 
<details>
<summary>🆕 <code>split_at()</code>, <code>chunks()</code>, <code>windows()</code></summary>
 
slice ভাগ করা বা টুকরো করে ঘোরা।
 
</details>
 
### Step 17 — Lifetimes
 
<details>
<summary>What are Lifetimes?</summary>
 
reference কতক্ষণ valid থাকবে তার হিসাব। কম্পাইলার এটা দিয়ে dangling reference আটকায়।
 
</details>
 
<details>
<summary>Lifetime annotations</summary>
 
`'a` চিহ্নে reference-এর সম্পর্ক বোঝানো। এটি কিছু বদলায় না, শুধু কম্পাইলারকে তথ্য দেয়।
 
</details>
 
<details>
<summary>Lifetime in functions</summary>
 
 
 
```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str { if a.len() > b.len() { a } else { b } }
```
 
</details>
 
<details>
<summary>Lifetime in structs</summary>
 
struct reference রাখলে lifetime লিখতে হয়।
 
```rust
struct Parser<'a> { text: &'a str }
```
 
</details>
 
<details>
<summary>Lifetime relationships</summary>
 
কোন reference কার চেয়ে বেশি বাঁচবে তার সম্পর্ক (`'b: 'a`)।
 
</details>
 
<details>
<summary>Lifetime elision</summary>
 
সহজ ক্ষেত্রে কম্পাইলার নিজেই lifetime বসিয়ে নেয়, তাই সবসময় লিখতে হয় না।
 
</details>
 
<details>
<summary>Static lifetime (<code>'static</code>)</summary>
 
পুরো প্রোগ্রামের সময় বেঁচে থাকে (যেমন string literal)।
 
</details>
 
<details>
<summary>Generic lifetimes</summary>
 
generic ও lifetime একসাথে।
 
```rust
fn f<'a, T>(x: &'a T) -> &'a T { x }
```
 
</details>
 
<details>
<summary>🆕 <code>impl</code> ব্লকে lifetime</summary>
 
 
 
```rust
impl<'a> Parser<'a> { }
```
 
</details>
 
<details>
<summary>🆕 Anonymous lifetime <code>'_</code></summary>
 
নাম না দিয়ে lifetime ইঙ্গিত করা।
 
</details>
 
<details>
<summary>🆕 কখন lifetime না লিখে owned মান নেবে</summary>
 
জটিল হলে `String` বা `clone()` ব্যবহার করা সহজ ও গ্রহণযোগ্য।
 
</details>
 
**Practice:**
 
- Ownership transfer examples
- Reference-based functions
- String manipulation
- Structs containing references
- Fix borrow checker errors
 
> **Phase 03 Completion Project:**
> Build a memory-safe in-memory User Management System.
 
---
 
## PHASE 04 — Collections & Error Handling
 
### Step 18 — Standard Collections
 
<details>
<summary>Vector (<code>Vec&lt;T&gt;</code>)</summary>
 
সাজানো ও বাড়তে পারে এমন তালিকা, ডিফল্ট পছন্দ।
 
</details>
 
<details>
<summary><code>String</code></summary>
 
UTF-8 টেক্সটের collection।
 
</details>
 
<details>
<summary><code>HashMap</code></summary>
 
key-value জোড়া, দ্রুত খোঁজা (JavaScript-এর Object/Map-এর মতো)।
 
```rust
let mut m = HashMap::new();
m.insert("a", 1);
```
 
</details>
 
<details>
<summary><code>HashSet</code></summary>
 
অনন্য মানের সেট, duplicate রাখে না।
 
</details>
 
<details>
<summary><code>BTreeMap</code></summary>
 
key অনুযায়ী সাজানো map।
 
</details>
 
<details>
<summary><code>BTreeSet</code></summary>
 
সাজানো সেট।
 
</details>
 
<details>
<summary>Collection iteration</summary>
 
`for`, `.iter()`, `.iter_mut()`, `.into_iter()` দিয়ে ঘোরা।
 
</details>
 
<details>
<summary>Collection ownership</summary>
 
collection-এ মান ঢোকালে মালিকানা collection-এর কাছে চলে যায়।
 
</details>
 
<details>
<summary>🆕 <code>HashMap</code>-এর Entry API</summary>
 
 
 
```rust
*map.entry(key).or_insert(0) += 1;
```
 
</details>
 
<details>
<summary>🆕 <code>VecDeque</code></summary>
 
দুই মুখ থেকেই দ্রুত যোগ-মোছা (queue)।
 
</details>
 
<details>
<summary>🆕 <code>BinaryHeap</code></summary>
 
priority queue।
 
</details>
 
<details>
<summary>🆕 Sorting ও custom ordering</summary>
 
`sort_by`, `sort_by_key`, `Ord` implement করে।
 
</details>
 
<details>
<summary>🆕 কোন collection কখন</summary>
 
ক্রম লাগলে `Vec`, দ্রুত খোঁজ লাগলে `HashMap`, সাজানো লাগলে `BTreeMap`।
 
</details>
 
<details>
<summary>🆕 <code>collect()</code> দিয়ে <code>HashMap</code> বানানো</summary>
 
iterator থেকে সরাসরি map তৈরি।
 
</details>
 
### Step 19 — Error Handling
 
<details>
<summary><code>Result&lt;T, E&gt;</code></summary>
 
সফল হলে `Ok(T)`, ব্যর্থ হলে `Err(E)`। Rust-এ exception নেই।
 
</details>
 
<details>
<summary><code>Option&lt;T&gt;</code></summary>
 
মান থাকা বা না থাকার হিসাব।
 
</details>
 
<details>
<summary><code>unwrap()</code></summary>
 
`Ok/Some`-এর মান বের করে, না থাকলে panic। প্রোডাকশনে এড়িয়ে চলো।
 
</details>
 
<details>
<summary><code>expect()</code></summary>
 
`unwrap()`-এর মতোই, কিন্তু নিজের error বার্তা দেওয়া যায়।
 
</details>
 
<details>
<summary><code>?</code> operator</summary>
 
error হলে সাথে সাথে ফাংশন থেকে error return করে দেয়।
 
```rust
let text = fs::read_to_string("a.txt")?;
```
 
</details>
 
<details>
<summary><code>panic!</code></summary>
 
প্রোগ্রাম থামিয়ে দেয়, শুধু অপ্রত্যাশিত ও অপূরণীয় ভুলের জন্য।
 
</details>
 
<details>
<summary><code>match</code> error handling</summary>
 
 
 
```rust
match result {
    Ok(v) => println!("{}", v),
    Err(e) => println!("error: {}", e),
}
```
 
</details>
 
<details>
<summary>Custom error types</summary>
 
নিজের `enum` দিয়ে বিভিন্ন error ধরন বোঝানো।
 
</details>
 
<details>
<summary>Error propagation</summary>
 
error নিজে সামলে না নিয়ে কলারের কাছে পাঠিয়ে দেওয়া।
 
</details>
 
<details>
<summary>Recoverable vs Unrecoverable errors</summary>
 
সামলানো যায় এমন error-এ `Result`, সামলানো যায় না এমন error-এ `panic!`।
 
</details>
 
<details>
<summary>🆕 <code>thiserror</code> ও <code>anyhow</code></summary>
 
`thiserror` লাইব্রেরির জন্য custom error সহজ করে, `anyhow` অ্যাপ্লিকেশনে সহজ error handling দেয়।
 
</details>
 
<details>
<summary>🆕 <code>From</code> trait ও <code>?</code>-এর রূপান্তর</summary>
 
এক error টাইপ থেকে আরেকটিতে স্বয়ংক্রিয় রূপান্তর।
 
</details>
 
<details>
<summary>🆕 <code>Box&lt;dyn Error&gt;</code></summary>
 
যেকোনো error ধরার সহজ উপায়।
 
</details>
 
<details>
<summary>🆕 <code>main()</code> থেকে <code>Result</code> return</summary>
 
 
 
```rust
fn main() -> Result<(), Box<dyn std::error::Error>> { Ok(()) }
```
 
</details>
 
<details>
<summary>🆕 <code>map_err</code>, <code>ok_or</code>, <code>unwrap_or_default</code></summary>
 
error ও Option নিয়ে কাজের ছোট helper।
 
</details>
 
<details>
<summary>🆕 কখন <code>panic!</code> করবে</summary>
 
শুধু যখন প্রোগ্রামের অবস্থা ভুল (bug), ব্যবহারকারীর ভুল ইনপুট নয়।
 
</details>
 
**Practice:**
 
- 🆕 ফাইল পড়ার প্রোগ্রামে custom error বানাও
 
### Step 20 — Modules & Packages
 
<details>
<summary>Modules (<code>mod</code>)</summary>
 
কোড গুছিয়ে ভাগ করার উপায়।
 
```rust
mod auth {
    pub fn login() {}
}
```
 
</details>
 
<details>
<summary><code>pub</code></summary>
 
ভেতরের জিনিস বাইরে থেকে ব্যবহারযোগ্য করে।
 
</details>
 
<details>
<summary>Private vs Public</summary>
 
ডিফল্টভাবে সবকিছু private। `pub` দিলে public।
 
</details>
 
<details>
<summary><code>use</code></summary>
 
পাথ ছোট করে নাম আনা।
 
```rust
use std::collections::HashMap;
```
 
</details>
 
<details>
<summary>Nested modules</summary>
 
module-এর ভেতরে module।
 
</details>
 
<details>
<summary>Module organization</summary>
 
বড় প্রজেক্টে ফোল্ডার ও ফাইল দিয়ে module সাজানো।
 
</details>
 
<details>
<summary>Crates</summary>
 
Rust-এর কম্পাইলেশন একক (library বা binary)।
 
</details>
 
<details>
<summary>Binary vs Library crates</summary>
 
Binary-তে `main.rs` (চালানো যায়), Library-তে `lib.rs` (অন্যরা ব্যবহার করে)।
 
</details>
 
<details>
<summary>Cargo package structure</summary>
 
`Cargo.toml`, `src/`, `tests/`, `examples/` ইত্যাদি ফোল্ডার কাঠামো।
 
</details>
 
<details>
<summary>🆕 <code>pub(crate)</code></summary>
 
শুধু নিজের crate-এর ভেতরে public।
 
</details>
 
<details>
<summary>🆕 <code>pub use</code> (re-export)</summary>
 
ভেতরের জিনিস সুন্দর পাথে বাইরে তুলে ধরা।
 
</details>
 
<details>
<summary>🆕 <code>crate::</code>, <code>self::</code>, <code>super::</code> পাথ</summary>
 
module পাথ লেখার তিনটি শুরুর বিন্দু।
 
</details>
 
<details>
<summary>🆕 ফাইল-ভিত্তিক module (<code>mod.rs</code> বা <code>name.rs</code>)</summary>
 
প্রতিটি module আলাদা ফাইলে রাখা।
 
</details>
 
<details>
<summary>🆕 বাইরের crate যোগ করা</summary>
 
`Cargo.toml`-এ dependency লিখে বা `cargo add` দিয়ে।
 
```rust
cargo add serde serde_json
```
 
</details>
 
<details>
<summary>🆕 <code>serde</code> ও <code>serde_json</code> পরিচিতি</summary>
 
struct ↔ JSON রূপান্তর। Task Manager প্রজেক্টে JSON সংরক্ষণে লাগবে।
 
</details>
 
<details>
<summary>🆕 <code>use ... as</code> ও glob import</summary>
 
নাম বদলে আনা বা `*` দিয়ে সব আনা।
 
</details>
 
### Step 21 — Macros
 
<details>
<summary><code>println!</code></summary>
 
টার্মিনালে প্রিন্ট করে।
 
</details>
 
<details>
<summary><code>format!</code></summary>
 
প্রিন্ট না করে `String` বানায়।
 
</details>
 
<details>
<summary><code>vec!</code></summary>
 
দ্রুত `Vec` বানায়।
 
</details>
 
<details>
<summary><code>panic!</code></summary>
 
প্রোগ্রাম থামিয়ে error দেখায়।
 
</details>
 
<details>
<summary>Declarative macros</summary>
 
pattern মিলিয়ে কোড তৈরি করে (`macro_rules!`)।
 
</details>
 
<details>
<summary><code>macro_rules!</code></summary>
 
নিজের declarative macro লেখার উপায়।
 
```rust
macro_rules! square {
    ($x:expr) => { $x * $x };
}
```
 
</details>
 
<details>
<summary>Procedural macro introduction</summary>
 
কোডকে ইনপুট হিসেবে নিয়ে কোড তৈরি করে, আরও শক্তিশালী কিন্তু জটিল।
 
</details>
 
<details>
<summary>Derive macros</summary>
 
`#[derive(Debug, Clone)]`-এর মতো স্বয়ংক্রিয় trait implementation।
 
</details>
 
<details>
<summary>🆕 <code>dbg!</code></summary>
 
ডিবাগের জন্য মানসহ ফাইল-লাইন প্রিন্ট করে।
 
</details>
 
<details>
<summary>🆕 <code>todo!</code>, <code>unimplemented!</code>, <code>unreachable!</code></summary>
 
অসম্পূর্ণ বা অসম্ভব কোড চিহ্নিত করা।
 
</details>
 
<details>
<summary>🆕 <code>assert!</code> পরিবার</summary>
 
`assert!`, `assert_eq!`, `assert_ne!` শর্ত যাচাই করে।
 
</details>
 
<details>
<summary>🆕 <code>write!</code> ও <code>writeln!</code></summary>
 
ফাইল বা buffer-এ ফরম্যাট করে লেখা।
 
</details>
 
<details>
<summary>🆕 Attribute macros (<code>#[...]</code>)</summary>
 
কোডে বাড়তি আচরণ যোগ করে (যেমন `#[tokio::main]`)।
 
</details>
 
<details>
<summary>🆕 Macro ও function-এর পার্থক্য</summary>
 
macro compile-time-এ কোড বানায়, যেকোনো সংখ্যক argument নিতে পারে।
 
</details>
 
**Practice:**
 
- 🆕 Task Manager-এ add/list/done/delete কমান্ড
 
> **Phase 04 Completion Project:**
> Build a CLI-based Task Manager with persistent JSON storage and proper error handling.
 
---
 
## PHASE 05 — Professional Rust Programming
 
এখান থেকে Rust-এর Advanced Language Features শুরু হবে।
 
### Step 22 — Generics
 
<details>
<summary>Generic functions</summary>
 
একই কোড একাধিক টাইপে চলে।
 
```rust
fn largest<T: PartialOrd>(a: T, b: T) -> T { if a > b { a } else { b } }
```
 
</details>
 
<details>
<summary>Generic structs</summary>
 
 
 
```rust
struct Point<T> { x: T, y: T }
```
 
</details>
 
<details>
<summary>Generic enums</summary>
 
`Option<T>` ও `Result<T, E>` এভাবেই তৈরি।
 
</details>
 
<details>
<summary>Generic methods</summary>
 
 
 
```rust
impl<T> Point<T> { fn x(&self) -> &T { &self.x } }
```
 
</details>
 
<details>
<summary>Multiple generic parameters</summary>
 
 
 
```rust
struct Pair<K, V> { key: K, value: V }
```
 
</details>
 
<details>
<summary>Generic constraints</summary>
 
trait bound দিয়ে বলে দেওয়া টাইপ কী পারতে হবে (`T: Display`)।
 
</details>
 
<details>
<summary>🆕 Turbofish (<code>::&lt;&gt;</code>)</summary>
 
টাইপ সরাসরি বলে দেওয়া।
 
```rust
let n = "5".parse::<i32>();
```
 
</details>
 
<details>
<summary>🆕 Monomorphization</summary>
 
কম্পাইলার প্রতিটি টাইপের জন্য আলাদা কোড বানায়, তাই generic-এ runtime খরচ নেই।
 
</details>
 
<details>
<summary>🆕 Const generics</summary>
 
সংখ্যার উপর generic।
 
```rust
struct Buffer<const N: usize> { data: [u8; N] }
```
 
</details>
 
<details>
<summary>🆕 Generics বনাম trait objects</summary>
 
generics compile-time-এ দ্রুত, trait objects runtime-এ নমনীয়।
 
</details>
 
### Step 23 — Traits
 
<details>
<summary>Trait declaration</summary>
 
আচরণের চুক্তি (অন্য ভাষার interface-এর মতো)।
 
```rust
trait Speak {
    fn speak(&self) -> String;
}
```
 
</details>
 
<details>
<summary>Trait implementation</summary>
 
 
 
```rust
impl Speak for Dog {
    fn speak(&self) -> String { "woof".into() }
}
```
 
</details>
 
<details>
<summary>Trait bounds</summary>
 
generic টাইপে শর্ত দেওয়া।
 
```rust
fn talk<T: Speak>(x: T) { }
```
 
</details>
 
<details>
<summary>Default implementations</summary>
 
trait-এ ডিফল্ট কোড দেওয়া, চাইলে override করা যায়।
 
</details>
 
<details>
<summary>Multiple traits</summary>
 
`T: Speak + Debug` এভাবে একাধিক শর্ত।
 
</details>
 
<details>
<summary><code>impl Trait</code></summary>
 
সংক্ষিপ্ত লেখা।
 
```rust
fn make() -> impl Speak { Dog }
```
 
</details>
 
<details>
<summary>Trait objects</summary>
 
একই trait implement করা ভিন্ন টাইপ একসাথে রাখা।
 
</details>
 
<details>
<summary><code>dyn Trait</code></summary>
 
runtime-এ বেছে নেওয়া (dynamic dispatch)।
 
```rust
let list: Vec<Box<dyn Speak>> = vec![Box::new(Dog)];
```
 
</details>
 
<details>
<summary><code>where</code> clauses</summary>
 
জটিল bound পরিষ্কারভাবে আলাদা লাইনে লেখা।
 
</details>
 
<details>
<summary>🆕 Associated types</summary>
 
trait-এর ভেতরে নির্ধারিত টাইপ (যেমন `Iterator::Item`)।
 
</details>
 
<details>
<summary>🆕 Supertraits</summary>
 
একটি trait অন্য trait-এর উপর নির্ভর করে।
 
```rust
trait Pet: Speak { }
```
 
</details>
 
<details>
<summary>🆕 Blanket implementations</summary>
 
শর্ত মেনে সব টাইপের জন্য একসাথে implement।
 
</details>
 
<details>
<summary>🆕 Orphan rule</summary>
 
নিজের নয় এমন trait-কে নিজের নয় এমন টাইপে implement করা যায় না।
 
</details>
 
<details>
<summary>🆕 Standard traits</summary>
 
`Debug`, `Display`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `Default`।
 
</details>
 
<details>
<summary>🆕 <code>From</code> / <code>Into</code> / <code>TryFrom</code></summary>
 
টাইপ রূপান্তরের প্রমিত উপায়।
 
</details>
 
<details>
<summary>🆕 <code>AsRef</code> / <code>Deref</code> / <code>Drop</code></summary>
 
reference রূপান্তর, auto-deref ও cleanup।
 
</details>
 
<details>
<summary>🆕 Object safety</summary>
 
সব trait দিয়ে `dyn Trait` বানানো যায় না, কিছু নিয়ম আছে।
 
</details>
 
<details>
<summary>🆕 Operator traits (<code>Add</code>, <code>Mul</code> ইত্যাদি)</summary>
 
`+`, `*` অপারেটরকে নিজের টাইপে কাজ করানো।
 
</details>
 
<details>
<summary>🆕 Static vs dynamic dispatch</summary>
 
generic = compile-time, `dyn` = runtime সিদ্ধান্ত।
 
</details>
 
### Step 24 — Advanced Lifetimes
 
<details>
<summary>Lifetime bounds</summary>
 
 
 
```rust
struct Ref<'a, T: 'a> { r: &'a T }
```
 
</details>
 
<details>
<summary>Multiple lifetimes</summary>
 
 
 
```rust
fn f<'a, 'b>(x: &'a str, y: &'b str) -> &'a str { x }
```
 
</details>
 
<details>
<summary>Lifetimes with generics</summary>
 
generic টাইপে লিখে দেওয়া যে টাইপের ভেতরের reference কতক্ষণ বাঁচবে।
 
</details>
 
<details>
<summary>Lifetimes with traits</summary>
 
trait object-এ lifetime।
 
```rust
Box<dyn Trait + 'a>
```
 
</details>
 
<details>
<summary>Higher-ranked trait bounds introduction</summary>
 
`for<'a>` লিখে বলা হয় "যেকোনো lifetime-এর জন্য"। closure নিয়ে কাজে এটি দেখা যায়।
 
</details>
 
<details>
<summary>🆕 <code>T: 'static</code> এর অর্থ</summary>
 
টাইপের ভেতরে কোনো non-static reference নেই। `&'static T`-এর থেকে আলাদা।
 
</details>
 
<details>
<summary>🆕 Lifetime subtyping ও variance (পরিচিতি)</summary>
 
লম্বা lifetime কোথায় ছোটটির জায়গায় বসতে পারে তার নিয়ম।
 
</details>
 
### Step 25 — Closures
 
<details>
<summary>Closure syntax</summary>
 
নামহীন ছোট ফাংশন।
 
```rust
let add = |a, b| a + b;
```
 
</details>
 
<details>
<summary>Closure parameters</summary>
 
`|x, y|` এর মধ্যে লেখা হয়।
 
</details>
 
<details>
<summary>Type inference</summary>
 
টাইপ সাধারণত কম্পাইলার বুঝে নেয়।
 
</details>
 
<details>
<summary>Capturing environment</summary>
 
বাইরের ভ্যারিয়েবল ব্যবহার করতে পারে।
 
```rust
let n = 5;
let f = |x| x + n;
```
 
</details>
 
<details>
<summary><code>Fn</code></summary>
 
শুধু পড়ে, একাধিকবার কল করা যায়।
 
</details>
 
<details>
<summary><code>FnMut</code></summary>
 
ক্যাপচার করা মান বদলায়, একাধিকবার কল করা যায়।
 
</details>
 
<details>
<summary><code>FnOnce</code></summary>
 
ক্যাপচার করা মান consume করে, একবারই কল করা যায়।
 
</details>
 
<details>
<summary>Closures as function parameters</summary>
 
 
 
```rust
fn run<F: Fn(i32) -> i32>(f: F) -> i32 { f(1) }
```
 
</details>
 
<details>
<summary>🆕 <code>move</code> closures</summary>
 
ক্যাপচার করা মানের মালিকানা closure-এ নিয়ে নেয় (thread-এ দরকার হয়)।
 
</details>
 
<details>
<summary>🆕 Closure return করা</summary>
 
 
 
```rust
fn make() -> impl Fn(i32) -> i32 { |x| x + 1 }
```
 
</details>
 
<details>
<summary>🆕 <code>Box&lt;dyn Fn&gt;</code></summary>
 
বিভিন্ন closure একই তালিকায় রাখা।
 
</details>
 
<details>
<summary>🆕 Struct-এর field-এ closure</summary>
 
callback ধরনের কাজে।
 
</details>
 
### Step 26 — Iterators
 
<details>
<summary><code>Iterator</code> trait</summary>
 
`next()` method দিয়ে একটি একটি করে মান দেয়।
 
</details>
 
<details>
<summary><code>iter()</code></summary>
 
আইটেমের reference (`&T`) দেয়।
 
</details>
 
<details>
<summary><code>iter_mut()</code></summary>
 
বদলানো যায় এমন reference (`&mut T`) দেয়।
 
</details>
 
<details>
<summary><code>into_iter()</code></summary>
 
মালিকানাসহ আইটেম দেয়।
 
</details>
 
<details>
<summary><code>map()</code></summary>
 
প্রতিটি আইটেম রূপান্তর করে।
 
</details>
 
<details>
<summary><code>filter()</code></summary>
 
শর্ত মানলে রাখে।
 
</details>
 
<details>
<summary><code>fold()</code></summary>
 
সব আইটেম একটি মানে জমা করে।
 
</details>
 
<details>
<summary><code>collect()</code></summary>
 
iterator থেকে `Vec`, `HashMap`, `String` ইত্যাদি বানায়।
 
</details>
 
<details>
<summary><code>enumerate()</code></summary>
 
index সহ আইটেম দেয়।
 
</details>
 
<details>
<summary><code>zip()</code></summary>
 
দুটি iterator জোড়া লাগায়।
 
</details>
 
<details>
<summary>Iterator adapters</summary>
 
`map`, `filter` ইত্যাদি, যেগুলো নতুন iterator ফেরত দেয়।
 
</details>
 
<details>
<summary>Lazy evaluation</summary>
 
`collect()`/`sum()`-এর মতো শেষ ধাপ না দেওয়া পর্যন্ত কিছু চলে না।
 
</details>
 
<details>
<summary>🆕 Custom iterator</summary>
 
নিজের struct-এ `Iterator` implement করা।
 
</details>
 
<details>
<summary>🆕 <code>take</code>, <code>skip</code>, <code>step_by</code>, <code>chain</code>, <code>rev</code></summary>
 
iterator-এর অংশ কাটা, জোড়া দেওয়া, উল্টানো।
 
</details>
 
<details>
<summary>🆕 <code>flat_map</code> ও <code>flatten</code></summary>
 
নেস্টেড তালিকা সমতল করা।
 
</details>
 
<details>
<summary>🆕 <code>any</code>, <code>all</code>, <code>find</code>, <code>position</code></summary>
 
শর্ত খোঁজার সহজ উপায়।
 
</details>
 
<details>
<summary>🆕 <code>sum</code>, <code>product</code>, <code>min</code>, <code>max</code>, <code>count</code></summary>
 
সাধারণ হিসাব।
 
</details>
 
<details>
<summary>🆕 <code>peekable</code>, <code>windows</code>, <code>chunks</code></summary>
 
সামনের মান দেখা ও টুকরো করে ঘোরা।
 
</details>
 
<details>
<summary>🆕 <code>collect::&lt;Result&lt;Vec&lt;_&gt;, _&gt;&gt;()</code></summary>
 
সব সফল হলে `Ok(Vec)`, একটিও ব্যর্থ হলে `Err`।
 
</details>
 
<details>
<summary>🆕 Iterator বনাম লুপ-এর গতি</summary>
 
সাধারণত একই গতি (zero-cost abstraction)।
 
</details>
 
### Step 27 — Smart Pointers
 
<details>
<summary><code>Box&lt;T&gt;</code></summary>
 
heap-এ মান রাখে, একক মালিকানা।
 
</details>
 
<details>
<summary><code>Rc&lt;T&gt;</code></summary>
 
একাধিক মালিক (single-thread), reference গুনে।
 
</details>
 
<details>
<summary><code>Arc&lt;T&gt;</code></summary>
 
`Rc`-এর thread-safe রূপ।
 
</details>
 
<details>
<summary><code>RefCell&lt;T&gt;</code></summary>
 
runtime-এ borrow নিয়ম যাচাই করে মান বদলানোর সুযোগ দেয়।
 
</details>
 
<details>
<summary><code>Cell&lt;T&gt;</code></summary>
 
ছোট `Copy` মান বদলানো, borrow ছাড়াই।
 
</details>
 
<details>
<summary><code>Mutex&lt;T&gt;</code></summary>
 
একসময়ে একটি thread-কেই ডেটা বদলাতে দেয়।
 
</details>
 
<details>
<summary><code>RwLock&lt;T&gt;</code></summary>
 
অনেক পাঠক বা একজন লেখক।
 
</details>
 
<details>
<summary>Interior mutability</summary>
 
immutable reference থাকা অবস্থায়ও ভেতরের মান বদলানো (`RefCell`, `Mutex`)।
 
</details>
 
<details>
<summary>Reference counting</summary>
 
কতজন মালিক আছে গুনে, শূন্য হলে মুছে ফেলে।
 
</details>
 
<details>
<summary>Smart pointer combinations</summary>
 
`Rc<RefCell<T>>` (single thread) ও `Arc<Mutex<T>>` (multi thread) সবচেয়ে প্রচলিত।
 
</details>
 
<details>
<summary>🆕 <code>Weak&lt;T&gt;</code> ও reference cycle</summary>
 
`Rc` চক্রে memory leak হয়, `Weak` তা এড়ায়।
 
</details>
 
<details>
<summary>🆕 <code>Deref</code> trait</summary>
 
smart pointer-কে সাধারণ reference-এর মতো ব্যবহার করতে দেয়।
 
</details>
 
<details>
<summary>🆕 <code>Cow&lt;T&gt;</code></summary>
 
দরকার হলে তবেই কপি করে (clone-on-write)।
 
</details>
 
<details>
<summary>🆕 <code>OnceCell</code> / <code>OnceLock</code></summary>
 
একবারই সেট করা যায় এমন মান।
 
</details>
 
<details>
<summary>🆕 <code>Box</code> দিয়ে recursive type</summary>
 
linked list বা tree বানাতে।
 
</details>
 
### Step 28 — Testing
 
<details>
<summary>Unit tests</summary>
 
ছোট ফাংশনের পরীক্ষা, কোডের ফাইলেই লেখা হয়।
 
</details>
 
<details>
<summary>Integration tests</summary>
 
`tests/` ফোল্ডারে পুরো crate-এর বাইরে থেকে পরীক্ষা।
 
</details>
 
<details>
<summary><code>#[test]</code></summary>
 
ফাংশনকে test হিসেবে চিহ্নিত করে।
 
</details>
 
<details>
<summary><code>assert!</code></summary>
 
শর্ত সত্য কিনা যাচাই।
 
</details>
 
<details>
<summary><code>assert_eq!</code></summary>
 
দুটি মান সমান কিনা।
 
</details>
 
<details>
<summary><code>assert_ne!</code></summary>
 
দুটি মান ভিন্ন কিনা।
 
</details>
 
<details>
<summary>Test modules</summary>
 
 
 
```rust
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn works() { assert_eq!(1 + 1, 2); }
}
```
 
</details>
 
<details>
<summary>Test organization</summary>
 
unit tests কোডের পাশে, integration tests আলাদা ফোল্ডারে।
 
</details>
 
<details>
<summary>Test-driven development basics</summary>
 
আগে test লেখো, তারপর পাস করানোর কোড, তারপর পরিষ্কার করো।
 
</details>
 
<details>
<summary>🆕 <code>#[should_panic]</code></summary>
 
panic হওয়াটাই প্রত্যাশিত হলে।
 
</details>
 
<details>
<summary>🆕 <code>Result</code> return করা test</summary>
 
test-এ `?` ব্যবহার করা যায়।
 
</details>
 
<details>
<summary>🆕 <code>cargo test</code> ফিল্টার ও <code>--nocapture</code></summary>
 
নির্দিষ্ট test চালানো ও প্রিন্ট দেখা।
 
</details>
 
<details>
<summary>🆕 Doc tests</summary>
 
documentation-এর উদাহরণও test হিসেবে চলে।
 
</details>
 
<details>
<summary>🆕 Trait দিয়ে mocking</summary>
 
dependency-কে trait-এ ঢুকিয়ে ফেক implementation দেওয়া।
 
</details>
 
<details>
<summary>🆕 Async test (<code>#[tokio::test]</code>)</summary>
 
async ফাংশনের test।
 
</details>
 
<details>
<summary>🆕 Property-based testing (<code>proptest</code>)</summary>
 
এলোমেলো ইনপুট দিয়ে নিয়ম যাচাই।
 
</details>
 
### Step 29 — Documentation
 
<details>
<summary>Rustdoc</summary>
 
কোড থেকে স্বয়ংক্রিয়ভাবে ডকুমেন্টেশন বানানোর টুল।
 
</details>
 
<details>
<summary>Documentation comments (<code>///</code>)</summary>
 
ফাংশন/struct-এর উপরে markdown দিয়ে লেখা হয়।
 
</details>
 
<details>
<summary>Module documentation</summary>
 
module-এর পরিচিতি `//!` দিয়ে।
 
</details>
 
<details>
<summary>Code examples</summary>
 
doc comment-এ কোড লিখলে সেগুলো test-ও হয়।
 
</details>
 
<details>
<summary><code>cargo doc</code></summary>
 
HTML ডকুমেন্টেশন তৈরি করে (`--open` দিলে ব্রাউজারে খোলে)।
 
</details>
 
<details>
<summary>Public API documentation</summary>
 
যা `pub`, তার ডকুমেন্টেশন থাকা উচিত।
 
</details>
 
<details>
<summary>🆕 <code># Examples</code>, <code># Errors</code>, <code># Panics</code> সেকশন</summary>
 
প্রমিত doc সেকশন।
 
</details>
 
<details>
<summary>🆕 <code>#![warn(missing_docs)]</code></summary>
 
ডকুমেন্টেশন বাদ পড়লে সতর্ক করে।
 
</details>
 
<details>
<summary>🆕 Intra-doc links</summary>
 
 
 
```rust
/// See [`User::new`].
```
 
</details>
 
<details>
<summary>🆕 docs.rs</summary>
 
crate publish করলে ডকুমেন্টেশন স্বয়ংক্রিয়ভাবে সেখানে হোস্ট হয়।
 
</details>
 
**Practice:**
 
- 🆕 প্রতিটি public function-এ doc comment ও উদাহরণ
 
> **Phase 05 Completion Project:**
> Build a reusable Rust library with generic data structures, traits, tests and documentation.
 
---
 
## PHASE 06 — Concurrency & Asynchronous Rust
 
Backend development-এর জন্য এই Phase অত্যন্ত গুরুত্বপূর্ণ।
 
### Step 30 — Concurrency
 
<details>
<summary>Threads</summary>
 
একসাথে একাধিক কাজ চালানোর OS-level একক।
 
</details>
 
<details>
<summary><code>std::thread</code></summary>
 
Rust-এর standard thread লাইব্রেরি।
 
</details>
 
<details>
<summary>Thread spawning</summary>
 
 
 
```rust
let h = thread::spawn(|| println!("hi from thread"));
```
 
</details>
 
<details>
<summary><code>join()</code></summary>
 
thread শেষ হওয়া পর্যন্ত অপেক্ষা করে।
 
```rust
h.join().unwrap();
```
 
</details>
 
<details>
<summary>Message passing</summary>
 
thread-গুলো ডেটা শেয়ার না করে বার্তা পাঠিয়ে যোগাযোগ করে।
 
</details>
 
<details>
<summary>Channels (<code>mpsc</code>)</summary>
 
multiple producer, single consumer channel।
 
```rust
let (tx, rx) = mpsc::channel();
```
 
</details>
 
<details>
<summary>Shared state</summary>
 
একাধিক thread একই ডেটা ব্যবহার করে। নিরাপদে করতে `Arc<Mutex<T>>`।
 
</details>
 
<details>
<summary><code>Mutex</code></summary>
 
একসময়ে একটি thread-ই ডেটা পায়।
 
</details>
 
<details>
<summary><code>Arc</code></summary>
 
thread-safe reference counting, থ্রেডের মাঝে মালিকানা ভাগ করতে।
 
</details>
 
<details>
<summary>Deadlocks</summary>
 
দুটি thread একে অপরের lock-এর জন্য অপেক্ষা করে আটকে থাকা।
 
</details>
 
<details>
<summary>Thread safety</summary>
 
ডেটা race ছাড়া একাধিক thread থেকে ব্যবহার করা যাওয়া।
 
</details>
 
<details>
<summary><code>Send</code> and <code>Sync</code></summary>
 
marker trait। `Send` = অন্য thread-এ পাঠানো যায়, `Sync` = একাধিক thread থেকে reference দেওয়া যায়।
 
</details>
 
<details>
<summary>🆕 Scoped threads (<code>thread::scope</code>)</summary>
 
local reference নিয়ে thread চালানো যায়।
 
</details>
 
<details>
<summary>🆕 <code>Condvar</code></summary>
 
কোনো শর্ত না হওয়া পর্যন্ত thread ঘুমিয়ে অপেক্ষা করে।
 
</details>
 
<details>
<summary>🆕 <code>Barrier</code></summary>
 
সবাই একটি বিন্দুতে না পৌঁছানো পর্যন্ত অপেক্ষা।
 
</details>
 
<details>
<summary>🆕 <code>thread_local!</code></summary>
 
প্রতি thread-এর নিজস্ব মান।
 
</details>
 
<details>
<summary>🆕 Thread-এ panic</summary>
 
একটি thread panic করলে `join()` `Err` দেয়।
 
</details>
 
<details>
<summary>🆕 <code>rayon</code> পরিচিতি</summary>
 
সহজে parallel iterator (`par_iter()`)।
 
</details>
 
### Step 31 — Asynchronous Programming
 
<details>
<summary>Synchronous vs Asynchronous</summary>
 
Sync-এ কাজ শেষ না হলে আটকে থাকে, Async-এ অপেক্ষার সময় অন্য কাজ চলে।
 
</details>
 
<details>
<summary>What are Futures?</summary>
 
ভবিষ্যতে শেষ হবে এমন কাজের বর্ণনা। `.await` না করা পর্যন্ত কিছু চলে না।
 
</details>
 
<details>
<summary><code>async</code></summary>
 
ফাংশন বা ব্লককে Future বানায়।
 
</details>
 
<details>
<summary><code>.await</code></summary>
 
Future শেষ হওয়া পর্যন্ত অপেক্ষা করে, কিন্তু thread আটকে রাখে না।
 
</details>
 
<details>
<summary>Async functions</summary>
 
 
 
```rust
async fn fetch() -> u32 { 42 }
```
 
</details>
 
<details>
<summary><code>Future</code> trait</summary>
 
Future-এর মূল trait, `poll()` দিয়ে কাজ করে।
 
</details>
 
<details>
<summary>Async execution</summary>
 
Future নিজে চলে না, runtime সেটিকে চালায়।
 
</details>
 
<details>
<summary>Async runtimes</summary>
 
Future চালানোর ইঞ্জিন (Tokio, async-std)।
 
</details>
 
<details>
<summary>Tokio fundamentals</summary>
 
Rust-এর সবচেয়ে জনপ্রিয় async runtime।
 
```rust
#[tokio::main]
async fn main() { }
```
 
</details>
 
<details>
<summary>Tasks</summary>
 
ছোট, হালকা, concurrent কাজ।
 
```rust
tokio::spawn(async { });
```
 
</details>
 
<details>
<summary>Async channels</summary>
 
`tokio::sync::mpsc` ইত্যাদি।
 
</details>
 
<details>
<summary>Async Mutex</summary>
 
`.await`-এর মধ্য দিয়ে lock ধরে রাখতে `tokio::sync::Mutex`।
 
</details>
 
<details>
<summary>Cancellation</summary>
 
চলমান task বা future বাতিল করা (drop করলেই বাতিল হয়)।
 
</details>
 
<details>
<summary>Timeouts</summary>
 
 
 
```rust
tokio::time::timeout(Duration::from_secs(5), work).await
```
 
</details>
 
<details>
<summary>🆕 <code>join!</code> ও <code>try_join!</code></summary>
 
একাধিক future একসাথে চালিয়ে সব শেষ হওয়ার অপেক্ষা।
 
</details>
 
<details>
<summary>🆕 <code>select!</code></summary>
 
যেটি আগে শেষ হয় সেটি নেওয়া।
 
</details>
 
<details>
<summary>🆕 <code>spawn_blocking</code></summary>
 
ভারী/blocking কাজ আলাদা thread-এ।
 
</details>
 
<details>
<summary>🆕 Async-এ blocking কোড এড়ানো</summary>
 
runtime thread আটকে গেলে পুরো সার্ভার ধীর হয়ে যায়।
 
</details>
 
<details>
<summary>🆕 <code>tokio::sync</code> (<code>oneshot</code>, <code>broadcast</code>, <code>watch</code>)</summary>
 
বিভিন্ন যোগাযোগের ধরন।
 
</details>
 
<details>
<summary>🆕 <code>Semaphore</code></summary>
 
একসাথে কতগুলো কাজ চলবে তার সীমা।
 
</details>
 
<details>
<summary>🆕 Streams (<code>tokio-stream</code>)</summary>
 
async iterator।
 
</details>
 
<details>
<summary>🆕 <code>tokio::time</code> (<code>sleep</code>, <code>interval</code>)</summary>
 
বিলম্ব ও নিয়মিত কাজ।
 
</details>
 
<details>
<summary>🆕 <code>CancellationToken</code></summary>
 
সুন্দরভাবে (graceful) বন্ধ করার সংকেত।
 
</details>
 
<details>
<summary>🆕 <code>Send</code> bound ও async</summary>
 
`tokio::spawn`-এ যাওয়া future `Send` হতে হয়।
 
</details>
 
<details>
<summary>🆕 Async-এ trait</summary>
 
`async fn` in traits ও `async-trait` crate।
 
</details>
 
**Practice:**
 
- 🆕 async HTTP client দিয়ে একসাথে ১০টি URL fetch করো
 
### Step 32 — Advanced Concurrency
 
<details>
<summary>Parallelism vs Concurrency</summary>
 
Concurrency = একসাথে অনেক কাজ সামলানো, Parallelism = সত্যিই একই সময়ে একাধিক কোরে চালানো।
 
</details>
 
<details>
<summary>Thread pools</summary>
 
আগে থেকে বানানো thread-এর দল, কাজ ভাগ করে দেয়।
 
</details>
 
<details>
<summary>Work distribution</summary>
 
কাজ সমানভাবে ভাগ করা।
 
</details>
 
<details>
<summary>Shared resources</summary>
 
একাধিক জায়গা থেকে ব্যবহৃত ডেটা সুরক্ষিত রাখা।
 
</details>
 
<details>
<summary>Lock contention</summary>
 
অনেক thread একই lock-এর জন্য লাইনে দাঁড়ালে গতি কমে।
 
</details>
 
<details>
<summary>Race conditions</summary>
 
কাজের ক্রমের ওপর ফলাফল নির্ভর করা ভুল। Rust safe code-এ ডেটা race আটকায়।
 
</details>
 
<details>
<summary>Atomic operations</summary>
 
lock ছাড়া নিরাপদ ছোট মান পরিবর্তন (`AtomicUsize`)।
 
</details>
 
<details>
<summary>Performance considerations</summary>
 
বেশি lock, বেশি clone ও blocking-এর খরচ খেয়াল রাখা।
 
</details>
 
<details>
<summary>🆕 <code>rayon</code> data parallelism</summary>
 
 
 
```rust
let sum: i32 = v.par_iter().sum();
```
 
</details>
 
<details>
<summary>🆕 Memory ordering (<code>Ordering</code>)</summary>
 
atomic অপারেশনের ক্রম নিয়ন্ত্রণ (`Relaxed`, `SeqCst`)।
 
</details>
 
<details>
<summary>🆕 <code>crossbeam</code> ও <code>parking_lot</code></summary>
 
দ্রুত channel ও lock।
 
</details>
 
<details>
<summary>🆕 <code>DashMap</code></summary>
 
concurrent HashMap।
 
</details>
 
<details>
<summary>🆕 Actor model</summary>
 
প্রতিটি actor নিজের state রাখে ও বার্তার মাধ্যমে কথা বলে।
 
</details>
 
<details>
<summary>🆕 Backpressure</summary>
 
consumer ধীর হলে producer-কে ধীর করা।
 
</details>
 
> **Phase 06 Completion Project:**
> Build an asynchronous task processing system using Tokio.
 
---
 
## PHASE 07 — Professional Developer Tools & Ecosystem
 
### Step 33 — Cargo Advanced
 
<details>
<summary>Cargo commands</summary>
 
`build`, `run`, `test`, `check`, `doc`, `clean`, `fmt`, `clippy` ইত্যাদি।
 
</details>
 
<details>
<summary>Dependencies</summary>
 
`Cargo.toml`-এর `[dependencies]` সেকশন।
 
</details>
 
<details>
<summary>Dependency versions</summary>
 
`"1.2"` মানে `^1.2`, সামঞ্জস্যপূর্ণ আপডেট নেয়।
 
</details>
 
<details>
<summary>Cargo features</summary>
 
optional ফিচার চালু/বন্ধ করার ব্যবস্থা।
 
```rust
tokio = { version = "1", features = ["full"] }
```
 
</details>
 
<details>
<summary>Cargo workspaces</summary>
 
একাধিক crate একই প্রজেক্টে একসাথে পরিচালনা।
 
</details>
 
<details>
<summary>Workspace members</summary>
 
workspace-এর অন্তর্ভুক্ত crate-এর তালিকা।
 
</details>
 
<details>
<summary>Build profiles</summary>
 
`dev` ও `release` প্রোফাইল, optimization-এর মাত্রা ঠিক করে।
 
</details>
 
<details>
<summary>Environment variables</summary>
 
`CARGO_*` ও নিজস্ব env ভ্যারিয়েবল ব্যবহার।
 
</details>
 
<details>
<summary>Build scripts</summary>
 
`build.rs`, কম্পাইলের আগে চলা কোড।
 
</details>
 
<details>
<summary>Publishing crates</summary>
 
`cargo publish` দিয়ে crates.io-তে প্রকাশ।
 
</details>
 
<details>
<summary>🆕 <code>rustup</code> ও toolchains</summary>
 
`stable`, `beta`, `nightly` সংস্করণ বদলানো ও আপডেট করা।
 
</details>
 
<details>
<summary>🆕 <code>cargo add</code>, <code>remove</code>, <code>update</code></summary>
 
dependency পরিচালনার কমান্ড।
 
</details>
 
<details>
<summary>🆕 <code>Cargo.lock</code></summary>
 
সঠিক ভার্সন লক করে রাখে (অ্যাপে commit করো)।
 
</details>
 
<details>
<summary>🆕 <code>cargo tree</code></summary>
 
dependency-র গাছ দেখায়।
 
</details>
 
<details>
<summary>🆕 <code>cargo install</code></summary>
 
CLI টুল ইনস্টল।
 
</details>
 
<details>
<summary>🆕 <code>cargo expand</code></summary>
 
macro-র তৈরি কোড দেখায়।
 
</details>
 
<details>
<summary>🆕 <code>cargo-watch</code> ও <code>cargo-nextest</code></summary>
 
ফাইল বদলালে স্বয়ংক্রিয় রান, দ্রুত test runner।
 
</details>
 
<details>
<summary>🆕 <code>rust-toolchain.toml</code></summary>
 
প্রজেক্টের জন্য Rust ভার্সন ঠিক করে দেয়।
 
</details>
 
<details>
<summary>🆕 Workspace dependencies inheritance</summary>
 
ভার্সন একবারই workspace-এ লিখে সব crate-এ ব্যবহার।
 
</details>
 
<details>
<summary>🆕 Editions (2018 / 2021 / 2024)</summary>
 
ভাষার সংস্করণ, পুরোনো কোড ভাঙে না।
 
</details>
 
<details>
<summary>🆕 Cross-compilation</summary>
 
অন্য OS/আর্কিটেকচারের জন্য বিল্ড (যেমন Linux সার্ভারের জন্য)।
 
</details>
 
<details>
<summary>🆕 SemVer</summary>
 
ভার্সন নম্বরের নিয়ম (major.minor.patch)।
 
</details>
 
### Step 34 — Code Quality
 
<details>
<summary><code>rustfmt</code></summary>
 
কোড স্বয়ংক্রিয়ভাবে ফরম্যাট করে (`cargo fmt`)।
 
</details>
 
<details>
<summary>Clippy</summary>
 
লিন্টার, ভুল ও খারাপ অভ্যাস ধরে (`cargo clippy`)।
 
</details>
 
<details>
<summary>Compiler warnings</summary>
 
সতর্কবার্তা উপেক্ষা না করে ঠিক করা।
 
</details>
 
<details>
<summary>Lint configuration</summary>
 
কোন lint চালু/বন্ধ হবে তার সেটিং।
 
</details>
 
<details>
<summary>Code organization</summary>
 
কোড ছোট module ও ফাইলে ভাগ করা।
 
</details>
 
<details>
<summary>Clean architecture basics</summary>
 
ব্যবসায়িক যুক্তি ও ডেটাবেস/ফ্রেমওয়ার্ক আলাদা রাখা।
 
</details>
 
<details>
<summary>Refactoring</summary>
 
আচরণ না বদলে কোড পরিষ্কার করা (test থাকলে নিরাপদ)।
 
</details>
 
<details>
<summary>Dependency auditing</summary>
 
dependency-তে নিরাপত্তা ত্রুটি আছে কিনা পরীক্ষা।
 
</details>
 
<details>
<summary>🆕 <code>cargo clippy -- -D warnings</code></summary>
 
warning থাকলে CI ব্যর্থ করা।
 
</details>
 
<details>
<summary>🆕 <code>cargo audit</code> ও <code>cargo deny</code></summary>
 
নিরাপত্তা ও লাইসেন্স যাচাই।
 
</details>
 
<details>
<summary>🆕 <code>cargo udeps</code></summary>
 
অব্যবহৃত dependency খোঁজা।
 
</details>
 
<details>
<summary>🆕 <code>rustfmt.toml</code></summary>
 
নিজের ফরম্যাট নিয়ম।
 
</details>
 
<details>
<summary>🆕 <code>rust-analyzer</code></summary>
 
VS Code-এ কোড কমপ্লিশন ও error দেখার টুল।
 
</details>
 
<details>
<summary>🆕 Pre-commit hook ও CI gate</summary>
 
commit বা PR-এ স্বয়ংক্রিয় fmt/clippy/test।
 
</details>
 
<details>
<summary>🆕 Rust API Guidelines</summary>
 
ভালো public API ডিজাইনের সরকারি নির্দেশিকা।
 
</details>
 
<details>
<summary>🆕 MSRV</summary>
 
crate সর্বনিম্ন কোন Rust ভার্সনে চলবে তা ঠিক করা।
 
</details>
 
### Step 35 — Performance
 
<details>
<summary>Memory allocation</summary>
 
heap allocation ধীর, তাই অপ্রয়োজনীয় allocation কমাও।
 
</details>
 
<details>
<summary>Stack vs Heap</summary>
 
Stack দ্রুত কিন্তু সীমিত, Heap নমনীয় কিন্তু ধীর।
 
</details>
 
<details>
<summary>Zero-cost abstractions</summary>
 
iterator, generics ব্যবহার করলেও হাতে লেখা কোডের মতোই গতি।
 
</details>
 
<details>
<summary>Benchmarking</summary>
 
গতি পরিমাপ। `cargo bench` বা `criterion`।
 
</details>
 
<details>
<summary>Profiling</summary>
 
কোথায় সময় যাচ্ছে তা খুঁজে বের করা।
 
</details>
 
<details>
<summary>Release builds</summary>
 
`cargo build --release`, অনেক দ্রুত।
 
</details>
 
<details>
<summary>Optimization</summary>
 
ধীর অংশ মেপে তবেই অপ্টিমাইজ করা।
 
</details>
 
<details>
<summary>Memory usage analysis</summary>
 
কত memory কোথায় যাচ্ছে তা দেখা।
 
</details>
 
<details>
<summary>🆕 <code>criterion</code></summary>
 
নির্ভরযোগ্য microbenchmark।
 
</details>
 
<details>
<summary>🆕 Flamegraph</summary>
 
CPU সময়ের ছবি।
 
```rust
cargo flamegraph
```
 
</details>
 
<details>
<summary>🆕 Release profile সেটিং (<code>lto</code>, <code>codegen-units</code>, <code>opt-level</code>)</summary>
 
গতি বাড়ায় বা বাইনারি ছোট করে।
 
</details>
 
<details>
<summary>🆕 অপ্রয়োজনীয় <code>clone()</code> এড়ানো</summary>
 
reference বা `Cow` ব্যবহার।
 
</details>
 
<details>
<summary>🆕 Cache locality</summary>
 
পাশাপাশি রাখা ডেটা (`Vec`) দ্রুত।
 
</details>
 
<details>
<summary>🆕 Allocator (<code>mimalloc</code>, <code>jemalloc</code>)</summary>
 
মেমরি বরাদ্দকারী বদলে সার্ভার দ্রুত করা।
 
</details>
 
<details>
<summary>🆕 <code>SmallVec</code> ও <code>with_capacity</code></summary>
 
ছোট সংগ্রহে heap এড়ানো।
 
</details>
 
### Step 36 — Advanced Rust
 
<details>
<summary>Advanced traits</summary>
 
associated consts, generic traits, supertraits ইত্যাদি।
 
</details>
 
<details>
<summary>Associated types</summary>
 
trait-এর ভেতরে নির্ধারিত টাইপ।
 
</details>
 
<details>
<summary>Type conversions</summary>
 
`From`, `Into`, `TryFrom`, `AsRef`।
 
</details>
 
<details>
<summary>Operator overloading</summary>
 
নিজের টাইপে `+`, `==`, `[]` ইত্যাদি।
 
```rust
impl Add for Point { /* ... */ }
```
 
</details>
 
<details>
<summary>Unsafe Rust fundamentals</summary>
 
`unsafe { }` ব্লকে কিছু নিয়ম নিজের দায়িত্বে ভাঙা যায়।
 
</details>
 
<details>
<summary>Raw pointers</summary>
 
`*const T`, `*mut T`। borrow checker এগুলো দেখে না।
 
</details>
 
<details>
<summary>FFI introduction</summary>
 
C লাইব্রেরির সাথে কথা বলা (`extern "C"`)।
 
</details>
 
<details>
<summary><code>Pin</code> and <code>Unpin</code></summary>
 
মেমরিতে জায়গা না বদলানোর নিশ্চয়তা, async-এর ভেতরে ব্যবহার হয়।
 
</details>
 
<details>
<summary>Advanced type system</summary>
 
সূক্ষ্ম টাইপ নিয়ম, GAT ইত্যাদি।
 
</details>
 
<details>
<summary><code>PhantomData</code></summary>
 
টাইপে এমন তথ্য রাখা যা আসলে ডেটা হিসেবে নেই।
 
</details>
 
<details>
<summary>Declarative and procedural macros</summary>
 
নিজের macro লেখার উন্নত স্তর।
 
</details>
 
<details>
<summary>🆕 Deref coercion</summary>
 
`&String` → `&str` স্বয়ংক্রিয় রূপান্তর।
 
</details>
 
<details>
<summary>🆕 GATs ও <code>async fn</code> in traits</summary>
 
আধুনিক trait ফিচার।
 
</details>
 
<details>
<summary>🆕 <code>const fn</code> ও const evaluation</summary>
 
compile-time-এ হিসাব।
 
</details>
 
<details>
<summary>🆕 Proc-macro crate (<code>syn</code>, <code>quote</code>)</summary>
 
নিজের derive macro লেখার ভিত্তি।
 
</details>
 
<details>
<summary>🆕 Typestate pattern</summary>
 
টাইপ দিয়ে অবস্থা বোঝানো, ভুল ক্রম compile-time-এ আটকে যায়।
 
</details>
 
<details>
<summary>🆕 <code>dyn Any</code> ও downcasting</summary>
 
runtime-এ টাইপ চেনা।
 
</details>
 
<details>
<summary>🆕 <code>repr(C)</code>, <code>transmute</code>, <code>MaybeUninit</code>, <code>ManuallyDrop</code></summary>
 
low-level মেমরি নিয়ন্ত্রণ।
 
</details>
 
<details>
<summary>🆕 <code>no_std</code> পরিচিতি</summary>
 
OS ছাড়া (embedded) Rust।
 
</details>
 
<details>
<summary>🆕 Miri</summary>
 
unsafe কোডের ভুল ধরার টুল।
 
</details>
 
> **Important:** Unsafe Rust, FFI এবং Compiler internals-এর গভীরে যাওয়ার আগে Safe Rust ভালোভাবে আয়ত্ত করতে হবে।
 
---
 
## PHASE 08 — Backend Development with Rust
 
এখান থেকে আমরা মূলত Durgam Backend-এর জন্য কাজ শুরু করব।
 
### Step 37 — Backend Fundamentals
 
<details>
<summary>Client-server architecture</summary>
 
ক্লায়েন্ট (ব্রাউজার/অ্যাপ) অনুরোধ পাঠায়, সার্ভার উত্তর দেয়।
 
</details>
 
<details>
<summary>HTTP fundamentals</summary>
 
ওয়েবের যোগাযোগের প্রোটোকল, request-response ভিত্তিক ও stateless।
 
</details>
 
<details>
<summary>HTTP methods</summary>
 
`GET` (পড়া), `POST` (তৈরি), `PUT/PATCH` (বদলানো), `DELETE` (মোছা)।
 
</details>
 
<details>
<summary>HTTP status codes</summary>
 
`2xx` সফল, `3xx` redirect, `4xx` ক্লায়েন্টের ভুল, `5xx` সার্ভারের ভুল।
 
</details>
 
<details>
<summary>Headers</summary>
 
অনুরোধ/উত্তরের মেটাডেটা (`Content-Type`, `Authorization` ইত্যাদি)।
 
</details>
 
<details>
<summary>Request and Response</summary>
 
ক্লায়েন্ট যা পাঠায় ও সার্ভার যা ফেরত দেয়।
 
</details>
 
<details>
<summary>REST API</summary>
 
রিসোর্স ও HTTP method দিয়ে সাজানো API ডিজাইন।
 
```rust
GET /users/42
```
 
</details>
 
<details>
<summary>JSON</summary>
 
ডেটা আদান-প্রদানের টেক্সট ফরম্যাট।
 
</details>
 
<details>
<summary>Serialization</summary>
 
Rust struct → JSON।
 
</details>
 
<details>
<summary>Deserialization</summary>
 
JSON → Rust struct।
 
```rust
#[derive(Serialize, Deserialize)]
struct User { name: String }
```
 
</details>
 
<details>
<summary>🆕 DNS, TCP ও IP-র সহজ ধারণা</summary>
 
ডোমেইন থেকে IP খোঁজা ও সংযোগ তৈরির ভিত্তি।
 
</details>
 
<details>
<summary>🆕 HTTPS ও TLS handshake</summary>
 
ডেটা এনক্রিপ্ট হয়ে যাওয়ার প্রক্রিয়া।
 
</details>
 
<details>
<summary>🆕 Cookies</summary>
 
ব্রাউজারে ছোট ডেটা রাখার ব্যবস্থা।
 
</details>
 
<details>
<summary>🆕 CORS</summary>
 
ভিন্ন origin থেকে ব্রাউজারের অনুরোধ অনুমতির নিয়ম।
 
</details>
 
<details>
<summary>🆕 Idempotency</summary>
 
একই অনুরোধ বারবার পাঠালেও ফলাফল একই থাকা (`GET`, `PUT`, `DELETE`)।
 
</details>
 
<details>
<summary>🆕 REST ডিজাইনের রীতি</summary>
 
রিসোর্সের নাম, pagination, filtering, versioning।
 
</details>
 
<details>
<summary>🆕 <code>Content-Type</code> ও <code>Accept</code></summary>
 
কোন ফরম্যাটে ডেটা যাবে ও চাওয়া হচ্ছে।
 
</details>
 
<details>
<summary>🆕 WebSocket-এর ধারণা</summary>
 
দুই দিকে স্থায়ী সংযোগ, chat-এর জন্য জরুরি।
 
</details>
 
<details>
<summary>🆕 HTTP/2 ও HTTP/3</summary>
 
দ্রুততর HTTP সংস্করণ।
 
</details>
 
<details>
<summary>🆕 OpenAPI / Swagger</summary>
 
API-র ডকুমেন্টেশন ও চুক্তি।
 
</details>
 
<details>
<summary>🆕 <code>curl</code>, Postman, <code>httpie</code></summary>
 
API পরীক্ষা করার টুল।
 
</details>
 
### Step 38 — Essential Rust Backend Libraries
 
<details>
<summary><b>Tokio</b> — Async Runtime</summary>
 
Rust-এর async কাজ চালানোর ইঞ্জিন।
 
</details>
 
<details>
<summary><b>Axum</b> — Web Framework</summary>
 
Tokio ও Tower-এর উপর তৈরি ওয়েব ফ্রেমওয়ার্ক।
 
</details>
 
<details>
<summary><b>Serde</b> — Serialization</summary>
 
struct ↔ JSON ইত্যাদি রূপান্তর।
 
</details>
 
<details>
<summary><b>SQLx</b> — Database Access</summary>
 
async ডেটাবেস লাইব্রেরি, raw SQL দিয়ে।
 
</details>
 
<details>
<summary><b>Tower</b> — Middleware and Services</summary>
 
middleware ও service-এর ভিত্তি।
 
</details>
 
<details>
<summary><b>Tracing</b> — Logging and Diagnostics</summary>
 
structured logging ও ট্রেসিং।
 
</details>
 
<details>
<summary><b>UUID</b> — Unique Identifiers</summary>
 
অনন্য আইডি তৈরি।
 
</details>
 
<details>
<summary><b>Validator</b> — Input Validation</summary>
 
ইনপুট যাচাই।
 
```rust
#[derive(Validate)]
struct Signup {
    #[validate(email)]
    email: String,
}
```
 
</details>
 
<details>
<summary>🆕 <code>anyhow</code> / <code>thiserror</code></summary>
 
error handling সহজ করার crate।
 
</details>
 
<details>
<summary>🆕 <code>reqwest</code></summary>
 
HTTP client।
 
</details>
 
<details>
<summary>🆕 <code>chrono</code> / <code>time</code></summary>
 
তারিখ ও সময়।
 
</details>
 
<details>
<summary>🆕 <code>dotenvy</code> ও <code>config</code></summary>
 
`.env` ও কনফিগারেশন লোড করা।
 
</details>
 
<details>
<summary>🆕 <code>clap</code></summary>
 
CLI argument পার্সার।
 
</details>
 
<details>
<summary>🆕 <code>tower-http</code></summary>
 
CORS, trace, compression, timeout middleware।
 
</details>
 
<details>
<summary>🆕 <code>argon2</code></summary>
 
নিরাপদ password hashing।
 
</details>
 
<details>
<summary>🆕 <code>jsonwebtoken</code></summary>
 
JWT তৈরি ও যাচাই।
 
</details>
 
<details>
<summary>🆕 <code>redis</code></summary>
 
Redis ক্লায়েন্ট।
 
</details>
 
<details>
<summary>🆕 <code>utoipa</code></summary>
 
Axum-এর জন্য OpenAPI ডকুমেন্টেশন।
 
</details>
 
<details>
<summary>🆕 <code>tokio-tungstenite</code></summary>
 
WebSocket।
 
</details>
 
<details>
<summary>🆕 <code>tracing-subscriber</code></summary>
 
log কীভাবে ও কোথায় দেখাবে/রাখবে তা ঠিক করে।
 
</details>
 
<details>
<summary>🆕 <code>rand</code></summary>
 
এলোমেলো সংখ্যা (নিরাপত্তা-সংবেদনশীল কাজে `OsRng`)।
 
</details>
 
<details>
<summary>🆕 SeaORM / Diesel</summary>
 
SQLx-এর বিকল্প ORM।
 
</details>
 
<details>
<summary>🆕 <code>deadpool</code> / <code>bb8</code></summary>
 
connection pool।
 
</details>
 
<details>
<summary>🆕 <code>mockall</code> / <code>wiremock</code></summary>
 
mocking ও HTTP ফেক সার্ভার।
 
</details>
 
<details>
<summary>🆕 <code>lettre</code></summary>
 
ইমেইল পাঠানো।
 
</details>
 
### Step 39 — Axum Framework
 
<details>
<summary>Router</summary>
 
URL পাথ ও handler-কে মেলায়।
 
```rust
let app = Router::new().route("/", get(home));
```
 
</details>
 
<details>
<summary>Routes</summary>
 
`.route("/users", get(list).post(create))`।
 
</details>
 
<details>
<summary>Handlers</summary>
 
অনুরোধ সামলানো async ফাংশন।
 
```rust
async fn home() -> &'static str { "ok" }
```
 
</details>
 
<details>
<summary>Extractors</summary>
 
অনুরোধ থেকে ডেটা বের করে handler-এর argument হিসেবে দেয়।
 
</details>
 
<details>
<summary>Request body</summary>
 
`Json<T>` দিয়ে JSON body নেওয়া।
 
</details>
 
<details>
<summary>JSON responses</summary>
 
`Json(data)` return করা।
 
</details>
 
<details>
<summary>Path parameters</summary>
 
`Path(id)` দিয়ে URL-এর অংশ।
 
```rust
async fn show(Path(id): Path<u32>) { }
```
 
</details>
 
<details>
<summary>Query parameters</summary>
 
`Query<T>` দিয়ে `?page=2`-এর মতো মান।
 
</details>
 
<details>
<summary>State management</summary>
 
`State<AppState>` দিয়ে DB pool, কনফিগ শেয়ার।
 
</details>
 
<details>
<summary>Middleware</summary>
 
অনুরোধের আগে/পরে চলা স্তর (auth, logging)।
 
</details>
 
<details>
<summary>Error responses</summary>
 
handler-এর error-কে সঠিক HTTP উত্তরে রূপ দেওয়া।
 
</details>
 
<details>
<summary>Custom extractors</summary>
 
নিজের extractor (যেমন logged-in user বের করা)।
 
</details>
 
<details>
<summary>Application structure</summary>
 
route, handler ও state সুন্দরভাবে ভাগ করা।
 
</details>
 
<details>
<summary>🆕 Nested routers</summary>
 
`.nest("/api", api_router)`।
 
</details>
 
<details>
<summary>🆕 <code>.layer()</code> ও <code>tower-http</code></summary>
 
CORS, Trace, Compression, Timeout যোগ করা।
 
</details>
 
<details>
<summary>🆕 <code>IntoResponse</code></summary>
 
নিজের টাইপকে HTTP response বানানো।
 
</details>
 
<details>
<summary>🆕 Form ও multipart upload</summary>
 
ফাইল আপলোড সামলানো।
 
</details>
 
<details>
<summary>🆕 WebSocket handler</summary>
 
Axum-এ WebSocket upgrade।
 
</details>
 
<details>
<summary>🆕 Static file সার্ভ</summary>
 
ফোল্ডার থেকে ফাইল দেওয়া।
 
</details>
 
<details>
<summary>🆕 Fallback handler (404)</summary>
 
কোনো route না মিললে।
 
</details>
 
<details>
<summary>🆕 Request body সীমা ও timeout</summary>
 
DoS আটকাতে।
 
</details>
 
<details>
<summary>🆕 Request ID ও Trace layer</summary>
 
প্রতি অনুরোধ ট্র্যাক করা।
 
</details>
 
<details>
<summary>🆕 Graceful shutdown</summary>
 
চলমান অনুরোধ শেষ করে সার্ভার বন্ধ।
 
</details>
 
<details>
<summary>🆕 <code>tower::ServiceExt::oneshot</code> দিয়ে test</summary>
 
সার্ভার না চালিয়ে handler পরীক্ষা।
 
</details>
 
### Step 40 — Database
 
<details>
<summary>PostgreSQL fundamentals</summary>
 
শক্তিশালী open-source রিলেশনাল ডেটাবেস।
 
</details>
 
<details>
<summary>SQL queries</summary>
 
`SELECT`, `INSERT`, `UPDATE`, `DELETE`, `JOIN`, `WHERE`, `ORDER BY`।
 
</details>
 
<details>
<summary>Database connection</summary>
 
`DATABASE_URL` দিয়ে সংযোগ।
 
</details>
 
<details>
<summary>SQLx</summary>
 
async, compile-time checked query সমর্থন।
 
</details>
 
<details>
<summary>Connection pooling</summary>
 
বারবার সংযোগ না খুলে আগের সংযোগ পুনর্ব্যবহার।
 
```rust
let pool = PgPoolOptions::new().max_connections(10).connect(&url).await?;
```
 
</details>
 
<details>
<summary>CRUD operations</summary>
 
Create, Read, Update, Delete।
 
</details>
 
<details>
<summary>Transactions</summary>
 
একসাথে সফল বা একসাথে ব্যর্থ হওয়া কাজের গুচ্ছ।
 
</details>
 
<details>
<summary>Database migrations</summary>
 
স্কিমার পরিবর্তন ভার্সন করে রাখা।
 
</details>
 
<details>
<summary>Prepared statements</summary>
 
query আগে কম্পাইল করে বাইন্ড করা। SQL injection আটকায়।
 
</details>
 
<details>
<summary>Indexes</summary>
 
খোঁজ দ্রুত করে, তবে লেখা সামান্য ধীর করে।
 
</details>
 
<details>
<summary>Database relationships</summary>
 
One-to-one, one-to-many, many-to-many।
 
</details>
 
<details>
<summary>Query optimization</summary>
 
ধীর query খুঁজে `EXPLAIN` দিয়ে ঠিক করা।
 
</details>
 
<details>
<summary>🆕 <code>sqlx-cli</code> ও migration কমান্ড</summary>
 
`sqlx migrate add`, `run`।
 
</details>
 
<details>
<summary>🆕 <code>query!</code> / <code>query_as!</code></summary>
 
compile-time-এ SQL যাচাই।
 
</details>
 
<details>
<summary>🆕 <code>FromRow</code></summary>
 
query ফলাফল সরাসরি struct-এ।
 
</details>
 
<details>
<summary>🆕 N+1 সমস্যা</summary>
 
লুপে বারবার query না করে JOIN বা batch ব্যবহার।
 
</details>
 
<details>
<summary>🆕 Pagination (offset বনাম cursor)</summary>
 
বড় তালিকা ভাগ করে আনা।
 
</details>
 
<details>
<summary>🆕 UUID বনাম serial primary key</summary>
 
কোনটা কখন ভালো।
 
</details>
 
<details>
<summary>🆕 <code>JSONB</code></summary>
 
JSON ডেটা Postgres-এ রাখা ও খোঁজা।
 
</details>
 
<details>
<summary>🆕 Row locking (<code>FOR UPDATE</code>)</summary>
 
একই row-এ একসাথে বদলানো এড়ানো।
 
</details>
 
<details>
<summary>🆕 Isolation levels</summary>
 
transaction একে অপরকে কতটা দেখবে।
 
</details>
 
<details>
<summary>🆕 <code>EXPLAIN ANALYZE</code></summary>
 
query কীভাবে চলছে তা দেখা।
 
</details>
 
<details>
<summary>🆕 Soft delete</summary>
 
মুছে না ফেলে `deleted_at` দিয়ে চিহ্নিত করা।
 
</details>
 
<details>
<summary>🆕 Backup (<code>pg_dump</code>)</summary>
 
ডেটাবেসের ব্যাকআপ।
 
</details>
 
### Step 41 — Authentication & Authorization
 
<details>
<summary>Authentication vs Authorization</summary>
 
Authentication = তুমি কে, Authorization = তুমি কী করতে পারবে।
 
</details>
 
<details>
<summary>Password hashing</summary>
 
পাসওয়ার্ড কখনো সরাসরি রাখা যায় না, hash করে রাখতে হয়।
 
</details>
 
<details>
<summary>Cryptographic fundamentals</summary>
 
hash, salt, encryption, signature-এর মূল ধারণা।
 
</details>
 
<details>
<summary>Session management</summary>
 
লগইন অবস্থা সার্ভারে রেখে ট্র্যাক করা।
 
</details>
 
<details>
<summary>Token-based authentication</summary>
 
সার্ভারে state না রেখে token দিয়ে পরিচয় যাচাই।
 
</details>
 
<details>
<summary>JWT fundamentals</summary>
 
signed token, header.payload.signature।
 
</details>
 
<details>
<summary>Access control</summary>
 
কে কোন রিসোর্স ব্যবহার করতে পারবে তা নিয়ন্ত্রণ।
 
</details>
 
<details>
<summary>Role-based access control</summary>
 
ভূমিকা অনুযায়ী অনুমতি (`admin`, `user`)।
 
</details>
 
<details>
<summary>Rate limiting</summary>
 
নির্দিষ্ট সময়ে অনুরোধের সীমা।
 
</details>
 
<details>
<summary>Request validation</summary>
 
ইনপুট ঠিক আছে কিনা যাচাই।
 
</details>
 
<details>
<summary>Secure error handling</summary>
 
ভেতরের তথ্য ফাঁস না করে ব্যবহারকারীকে সাধারণ error দেখানো।
 
</details>
 
<details>
<summary>🆕 Argon2id</summary>
 
বর্তমানে প্রস্তাবিত password hashing অ্যালগরিদম।
 
</details>
 
<details>
<summary>🆕 Access ও Refresh token</summary>
 
ছোট মেয়াদি access token, দীর্ঘ মেয়াদি refresh token।
 
</details>
 
<details>
<summary>🆕 Token rotation ও revocation</summary>
 
refresh token বদলে ফেলা ও বাতিলের তালিকা।
 
</details>
 
<details>
<summary>🆕 Cookie flags (<code>HttpOnly</code>, <code>Secure</code>, <code>SameSite</code>)</summary>
 
cookie-র নিরাপত্তা সেটিং।
 
</details>
 
<details>
<summary>🆕 OAuth2 / OIDC পরিচিতি</summary>
 
"Google দিয়ে লগইন" এর পেছনের মান।
 
</details>
 
<details>
<summary>🆕 2FA / TOTP</summary>
 
দুই ধাপে যাচাই।
 
</details>
 
<details>
<summary>🆕 Password reset ও email verification</summary>
 
নিরাপদ ফ্লো।
 
</details>
 
<details>
<summary>🆕 Brute-force সুরক্ষা ও lockout</summary>
 
বারবার ভুল পাসওয়ার্ড দিলে আটকানো।
 
</details>
 
<details>
<summary>🆕 API keys</summary>
 
মেশিন-টু-মেশিন ব্যবহারে।
 
</details>
 
<details>
<summary>🆕 Constant-time comparison</summary>
 
timing attack এড়াতে।
 
</details>
 
<details>
<summary>🆕 CSRF</summary>
 
cookie ব্যবহারে ভুয়া অনুরোধ আটকানো।
 
</details>
 
### Step 42 — Backend Architecture
 
<details>
<summary>Layered architecture</summary>
 
কোড স্তরে ভাগ (route → handler → service → repository)।
 
</details>
 
<details>
<summary>Routes</summary>
 
URL ও handler মেলানোর স্তর।
 
</details>
 
<details>
<summary>Handlers</summary>
 
HTTP অনুরোধ সামলায়, ব্যবসায়িক যুক্তি রাখে না।
 
</details>
 
<details>
<summary>Services</summary>
 
ব্যবসায়িক যুক্তি এখানে।
 
</details>
 
<details>
<summary>Repositories</summary>
 
ডেটাবেসের সাথে কথা বলে।
 
</details>
 
<details>
<summary>Models</summary>
 
ডেটাবেসের কাঠামো প্রকাশকারী struct।
 
</details>
 
<details>
<summary>DTOs</summary>
 
API-র ইনপুট/আউটপুটের জন্য আলাদা struct (ডেটাবেস model সরাসরি ফাঁস না করতে)।
 
</details>
 
<details>
<summary>Interfaces and traits</summary>
 
repository/service-কে trait দিয়ে আলাদা করা, যাতে mock করা যায়।
 
</details>
 
<details>
<summary>Dependency management</summary>
 
কোন অংশ কার উপর নির্ভর করে তা পরিচ্ছন্ন রাখা।
 
</details>
 
<details>
<summary>Error architecture</summary>
 
একটি কেন্দ্রীয় `AppError` ও তার HTTP রূপান্তর।
 
</details>
 
<details>
<summary>Configuration management</summary>
 
কনফিগ এক জায়গা থেকে লোড।
 
</details>
 
<details>
<summary>Environment separation</summary>
 
dev, staging, production আলাদা সেটিং।
 
</details>
 
<details>
<summary>Feature-based modules</summary>
 
`users/`, `chats/` এভাবে ফিচার অনুযায়ী ফোল্ডার।
 
</details>
 
<details>
<summary>🆕 <code>AppState</code> ও dependency injection</summary>
 
state-এ service/pool রেখে handler-এ পাঠানো।
 
</details>
 
<details>
<summary>🆕 Hexagonal / Clean architecture</summary>
 
domain-কে framework থেকে আলাদা রাখা।
 
</details>
 
<details>
<summary>🆕 Workspace ভাগ (<code>api</code>, <code>domain</code>, <code>db</code>, <code>shared</code>)</summary>
 
আলাদা crate-এ স্পষ্ট সীমানা।
 
</details>
 
<details>
<summary>🆕 Error → HTTP mapping</summary>
 
`impl IntoResponse for AppError`।
 
</details>
 
<details>
<summary>🆕 Request ও Response DTO আলাদা রাখা</summary>
 
ভেতরের ডেটা অনিচ্ছাকৃত ফাঁস রোধ।
 
</details>
 
<details>
<summary>🆕 API versioning (<code>/v1</code>)</summary>
 
পরিবর্তনে পুরোনো ক্লায়েন্ট না ভাঙা।
 
</details>
 
<details>
<summary>🆕 Service-এ transaction সামলানো</summary>
 
একাধিক repository কাজ একই transaction-এ।
 
</details>
 
<details>
<summary>🆕 DDD ও CQRS পরিচিতি</summary>
 
বড় প্রজেক্টের জন্য ধারণা (পরে পড়লেও চলবে)।
 
</details>
 
### Step 43 — Security
 
<details>
<summary>Input validation</summary>
 
সব ইনপুট অবিশ্বাস করে যাচাই করা।
 
</details>
 
<details>
<summary>SQL injection prevention</summary>
 
সবসময় parameterized query, কখনো string জোড়া নয়।
 
</details>
 
<details>
<summary>Authentication security</summary>
 
নিরাপদ পাসওয়ার্ড, token, session।
 
</details>
 
<details>
<summary>Authorization checks</summary>
 
প্রতিটি অনুরোধে "এই ব্যবহারকারী কি পারবে?" যাচাই।
 
</details>
 
<details>
<summary>Secret management</summary>
 
API key, পাসওয়ার্ড কোডে বা Git-এ না রাখা, env/secret manager ব্যবহার।
 
</details>
 
<details>
<summary>TLS/HTTPS</summary>
 
যোগাযোগ এনক্রিপ্ট করা।
 
</details>
 
<details>
<summary>Rate limiting</summary>
 
অপব্যবহার ও DoS ঠেকানো।
 
</details>
 
<details>
<summary>CORS</summary>
 
কোন origin অনুমতি পাবে তা সীমিত রাখা।
 
</details>
 
<details>
<summary>Secure headers</summary>
 
`Strict-Transport-Security`, `X-Content-Type-Options`, `Content-Security-Policy` ইত্যাদি।
 
</details>
 
<details>
<summary>Logging security</summary>
 
log-এ পাসওয়ার্ড/token না রাখা।
 
</details>
 
<details>
<summary>Dependency auditing</summary>
 
`cargo audit` নিয়মিত চালানো।
 
</details>
 
<details>
<summary>Threat modeling</summary>
 
কে কীভাবে আক্রমণ করতে পারে তা আগে থেকে ভাবা।
 
</details>
 
<details>
<summary>🆕 OWASP Top 10</summary>
 
ওয়েব নিরাপত্তার সবচেয়ে সাধারণ ঝুঁকির তালিকা।
 
</details>
 
<details>
<summary>🆕 XSS ও CSRF</summary>
 
স্ক্রিপ্ট ইনজেকশন ও ভুয়া অনুরোধ।
 
</details>
 
<details>
<summary>🆕 SSRF</summary>
 
সার্ভারকে দিয়ে ভেতরের নেটওয়ার্কে অনুরোধ করানো।
 
</details>
 
<details>
<summary>🆕 Mass assignment</summary>
 
ক্লায়েন্ট থেকে অনুমতিহীন field বদলানো আটকানো।
 
</details>
 
<details>
<summary>🆕 Path traversal ও নিরাপদ file upload</summary>
 
`../` দিয়ে ফাইল পড়া আটকানো, আপলোডের ধরন/সাইজ যাচাই।
 
</details>
 
<details>
<summary>🆕 Timing attack</summary>
 
সময় মেপে তথ্য বের করা আটকাতে constant-time compare।
 
</details>
 
<details>
<summary>🆕 Least privilege</summary>
 
ডেটাবেস ইউজার ও সার্ভিসকে ন্যূনতম অনুমতি দেওয়া।
 
</details>
 
<details>
<summary>🆕 Fuzzing (<code>cargo fuzz</code>)</summary>
 
এলোমেলো ইনপুট দিয়ে ভুল খোঁজা।
 
</details>
 
<details>
<summary>🆕 Body size limit ও timeout</summary>
 
সম্পদ ফুরিয়ে দেওয়ার আক্রমণ ঠেকানো।
 
</details>
 
### Step 44 — Production Engineering
 
<details>
<summary>Structured logging</summary>
 
JSON লগ, যেগুলো খোঁজা সহজ।
 
</details>
 
<details>
<summary>Observability</summary>
 
logs, metrics ও traces দিয়ে সিস্টেমের অবস্থা বোঝা।
 
</details>
 
<details>
<summary>Metrics</summary>
 
অনুরোধ সংখ্যা, latency, error rate মাপা।
 
</details>
 
<details>
<summary>Distributed tracing</summary>
 
একটি অনুরোধ কোন কোন সার্ভিসে গেল তার পথ।
 
</details>
 
<details>
<summary>Health checks</summary>
 
`/health` endpoint, সার্ভার ঠিক আছে কিনা।
 
</details>
 
<details>
<summary>Graceful shutdown</summary>
 
চলমান কাজ শেষ করে বন্ধ হওয়া।
 
</details>
 
<details>
<summary>Database connection management</summary>
 
pool-এর আকার ও timeout ঠিক রাখা।
 
</details>
 
<details>
<summary>Caching</summary>
 
ঘনঘন ব্যবহৃত ডেটা দ্রুত জায়গায় রাখা।
 
</details>
 
<details>
<summary>Background jobs</summary>
 
অনুরোধের বাইরে আলাদাভাবে চালানো কাজ (ইমেইল, রিপোর্ট)।
 
</details>
 
<details>
<summary>Message queues</summary>
 
কাজ জমিয়ে রেখে ধাপে ধাপে প্রক্রিয়া।
 
</details>
 
<details>
<summary>Docker</summary>
 
অ্যাপকে কনটেইনারে প্যাকেজ করা।
 
</details>
 
<details>
<summary>CI/CD</summary>
 
কোড পুশ করলে স্বয়ংক্রিয় test, build ও deploy।
 
</details>
 
<details>
<summary>Deployment</summary>
 
সার্ভারে অ্যাপ চালু করা।
 
</details>
 
<details>
<summary>Monitoring</summary>
 
সিস্টেমের উপর নিয়মিত নজর ও সতর্কবার্তা।
 
</details>
 
<details>
<summary>Load testing</summary>
 
অনেক ব্যবহারকারী কল্পনা করে চাপ পরীক্ষা।
 
</details>
 
<details>
<summary>🆕 Redis caching</summary>
 
দ্রুত in-memory ক্যাশ।
 
</details>
 
<details>
<summary>🆕 RabbitMQ / Kafka / NATS</summary>
 
জনপ্রিয় message broker।
 
</details>
 
<details>
<summary>🆕 OpenTelemetry</summary>
 
trace ও metric-এর মান।
 
</details>
 
<details>
<summary>🆕 Prometheus ও Grafana</summary>
 
metrics সংগ্রহ ও ড্যাশবোর্ড।
 
</details>
 
<details>
<summary>🆕 Docker multi-stage build</summary>
 
ছোট ও নিরাপদ ইমেজ বানানো।
 
</details>
 
<details>
<summary>🆕 <code>cargo-chef</code></summary>
 
Docker build-এ dependency ক্যাশ করে দ্রুত build।
 
</details>
 
<details>
<summary>🆕 GitHub Actions CI/CD</summary>
 
স্বয়ংক্রিয় pipeline।
 
</details>
 
<details>
<summary>🆕 Dokploy / VPS deploy</summary>
 
নিজের সার্ভারে Docker দিয়ে ডিপ্লয়।
 
</details>
 
<details>
<summary>🆕 Nginx / Caddy reverse proxy</summary>
 
SSL, load balancing ও রাউটিং।
 
</details>
 
<details>
<summary>🆕 Zero-downtime deploy ও rollback</summary>
 
বন্ধ না করে আপডেট, সমস্যা হলে আগের ভার্সনে ফেরা।
 
</details>
 
<details>
<summary>🆕 12-factor app</summary>
 
আধুনিক সার্ভিস তৈরির নীতিমালা।
 
</details>
 
<details>
<summary>🆕 <code>k6</code> / <code>oha</code> / <code>wrk</code></summary>
 
load testing টুল।
 
</details>
 
<details>
<summary>🆕 Alerting ও log aggregation</summary>
 
সমস্যা হলে জানানো, সব লগ এক জায়গায় দেখা (Loki/ELK)।
 
</details>
 
---
 
## PHASE 09 — Durgam Backend Development
 
এখন শেখা বিষয়গুলো বাস্তব প্রজেক্টে প্রয়োগ করব।
 
### Step 45 — Project Foundation
 
<details>
<summary>Rust workspace</summary>
 
একাধিক crate নিয়ে একটি প্রজেক্ট (যেমন `api`, `core`, `db`)।
 
</details>
 
<details>
<summary>Backend project structure</summary>
 
ফোল্ডার ও module-এর পরিষ্কার কাঠামো।
 
</details>
 
<details>
<summary>Axum server</summary>
 
প্রথম সার্ভার ও রাউটার চালু করা।
 
</details>
 
<details>
<summary>Configuration</summary>
 
`.env` ও কনফিগ struct থেকে সেটিং লোড।
 
</details>
 
<details>
<summary>Database connection</summary>
 
PostgreSQL pool তৈরি ও `AppState`-এ রাখা।
 
</details>
 
<details>
<summary>Logging</summary>
 
`tracing` চালু করে structured log।
 
</details>
 
<details>
<summary>Error handling</summary>
 
কেন্দ্রীয় `AppError` ও HTTP রূপান্তর।
 
</details>
 
<details>
<summary>🆕 SQLx migrations সেটআপ</summary>
 
শুরু থেকেই স্কিমা ভার্সন করা।
 
</details>
 
<details>
<summary>🆕 Health endpoint</summary>
 
`/health` দিয়ে সার্ভার ঠিক আছে কিনা।
 
</details>
 
<details>
<summary>🆕 Dockerfile ও Docker Compose</summary>
 
সার্ভারের সাথে Postgres/Redis একসাথে চালানো।
 
</details>
 
<details>
<summary>🆕 প্রাথমিক CI (fmt, clippy, test)</summary>
 
প্রথম দিন থেকেই মান ঠিক রাখা।
 
</details>
 
<details>
<summary>🆕 OpenAPI ডকুমেন্টেশন সেটআপ</summary>
 
API-র স্বয়ংক্রিয় ডকুমেন্টেশন।
 
</details>
 
### Step 46 — Identity System
 
<details>
<summary>Blockchain-inspired identity</summary>
 
পাসওয়ার্ডের বদলে key pair-ই ব্যবহারকারীর পরিচয়।
 
</details>
 
<details>
<summary>Cryptographic key concepts</summary>
 
key তৈরি, সংরক্ষণ ও ব্যবহারের মূল ধারণা।
 
</details>
 
<details>
<summary>Public/private key concepts</summary>
 
private key গোপন থাকে ও সই করে, public key সবাই দেখে ও যাচাই করে।
 
</details>
 
<details>
<summary>Identity verification</summary>
 
সই যাচাই করে প্রমাণ করা যে ব্যবহারকারীর কাছে private key আছে।
 
</details>
 
<details>
<summary>Recovery phrase architecture</summary>
 
mnemonic শব্দ থেকে key পুনরুদ্ধার (যেমন BIP-39)।
 
</details>
 
<details>
<summary>Secure challenge-response</summary>
 
সার্ভার এলোমেলো challenge দেয়, ক্লায়েন্ট সই করে ফেরত দেয়।
 
</details>
 
<details>
<summary>Signature verification</summary>
 
সার্ভার public key দিয়ে সই সঠিক কিনা দেখে।
 
</details>
 
<details>
<summary>🆕 Ed25519 (<code>ed25519-dalek</code>)</summary>
 
দ্রুত ও নিরাপদ সিগনেচার অ্যালগরিদম।
 
</details>
 
<details>
<summary>🆕 BIP-39 mnemonic (<code>bip39</code>)</summary>
 
recovery phrase তৈরির প্রমিত উপায়।
 
</details>
 
<details>
<summary>🆕 Key derivation (HKDF / Argon2)</summary>
 
এক সিক্রেট থেকে একাধিক key বানানো।
 
</details>
 
<details>
<summary>🆕 Nonce ও challenge-এর মেয়াদ</summary>
 
পুরোনো challenge পুনর্ব্যবহার আটকানো।
 
</details>
 
<details>
<summary>🆕 নিরাপদ random (<code>OsRng</code>) ও <code>zeroize</code></summary>
 
key তৈরিতে ভালো randomness ও ব্যবহার শেষে মেমরি মুছে ফেলা।
 
</details>
 
<details>
<summary>🆕 Public key কে user ID হিসেবে ব্যবহার</summary>
 
পরিচয় ও ঠিকানা একসাথে।
 
</details>
 
<details>
<summary>🆕 Multi-device ও key backup-এর ঝুঁকি</summary>
 
একাধিক ডিভাইসে একই পরিচয়ের জটিলতা।
 
</details>
 
### Step 47 — Chat Backend
 
<details>
<summary>User identity</summary>
 
চ্যাটে কে কে তা নিশ্চিত করা।
 
</details>
 
<details>
<summary>Conversations</summary>
 
দুজন বা গ্রুপের কথোপকথনের মডেল।
 
</details>
 
<details>
<summary>Message delivery</summary>
 
বার্তা সঠিকভাবে প্রাপকের কাছে পৌঁছানো।
 
</details>
 
<details>
<summary>WebSocket</summary>
 
স্থায়ী দ্বিমুখী সংযোগ।
 
</details>
 
<details>
<summary>Real-time communication</summary>
 
বার্তা সাথে সাথে পৌঁছানো।
 
</details>
 
<details>
<summary>Online/offline presence</summary>
 
কে অনলাইনে আছে তা জানানো।
 
</details>
 
<details>
<summary>Connection management</summary>
 
সংযোগ রেজিস্ট্রি, বিচ্ছিন্ন হওয়া সামলানো।
 
</details>
 
<details>
<summary>Message synchronization</summary>
 
অফলাইন থেকে ফিরে এসে মিস করা বার্তা পাওয়া।
 
</details>
 
<details>
<summary>🆕 Delivery receipts (sent / delivered / read)</summary>
 
বার্তার অবস্থা।
 
</details>
 
<details>
<summary>🆕 Offline message queue</summary>
 
প্রাপক অফলাইন থাকলে জমিয়ে রাখা।
 
</details>
 
<details>
<summary>🆕 Message ID ও ordering (ULID / Snowflake)</summary>
 
বার্তার সঠিক ক্রম।
 
</details>
 
<details>
<summary>🆕 Idempotency ও deduplication</summary>
 
নেটওয়ার্ক সমস্যায় একই বার্তা দুইবার না যাওয়া।
 
</details>
 
<details>
<summary>🆕 Heartbeat (ping/pong) ও reconnect backoff</summary>
 
সংযোগ জীবিত রাখা ও ধীরে ধীরে পুনঃসংযোগ।
 
</details>
 
<details>
<summary>🆕 History pagination</summary>
 
পুরোনো বার্তা ভাগ করে আনা।
 
</details>
 
<details>
<summary>🆕 Group chat</summary>
 
একাধিক সদস্য ও অনুমতি।
 
</details>
 
<details>
<summary>🆕 File/media attachment</summary>
 
বড় ফাইল টুকরো করে আপলোড।
 
</details>
 
<details>
<summary>🆕 Push notification</summary>
 
অ্যাপ বন্ধ থাকলেও জানানো।
 
</details>
 
<details>
<summary>🆕 WebSocket scale (Redis pub/sub)</summary>
 
একাধিক সার্ভারে বার্তা পৌঁছানো।
 
</details>
 
### Step 48 — Security & Reliability
 
<details>
<summary>End-to-end encryption architecture</summary>
 
শুধু প্রেরক ও প্রাপক বার্তা পড়তে পারবে, সার্ভার নয়।
 
</details>
 
<details>
<summary>Key management</summary>
 
key তৈরি, সংরক্ষণ, বিতরণ ও বাতিল।
 
</details>
 
<details>
<summary>Secure authentication</summary>
 
নিরাপদ লগইন ও token পদ্ধতি।
 
</details>
 
<details>
<summary>Replay attack prevention</summary>
 
পুরোনো বৈধ বার্তা আবার পাঠিয়ে ধোঁকা দেওয়া আটকানো (nonce/timestamp)।
 
</details>
 
<details>
<summary>Rate limiting</summary>
 
অপব্যবহার সীমিত রাখা।
 
</details>
 
<details>
<summary>Abuse prevention</summary>
 
spam ও বাজে আচরণ ঠেকানো।
 
</details>
 
<details>
<summary>Secure session handling</summary>
 
session চুরি ও অপব্যবহার আটকানো।
 
</details>
 
<details>
<summary>Audit logging</summary>
 
গুরুত্বপূর্ণ কাজের অপরিবর্তনীয় নথি।
 
</details>
 
<details>
<summary>🆕 X25519 key exchange</summary>
 
দুই পক্ষ নিরাপদে শেয়ার্ড সিক্রেট বানায়।
 
</details>
 
<details>
<summary>🆕 AEAD (AES-GCM / ChaCha20-Poly1305)</summary>
 
এনক্রিপশনের সাথে যাচাইও।
 
</details>
 
<details>
<summary>🆕 Double Ratchet / Signal protocol</summary>
 
প্রতি বার্তায় নতুন key, শীর্ষ মানের chat এনক্রিপশন।
 
</details>
 
<details>
<summary>🆕 Forward secrecy ও post-compromise security</summary>
 
key চুরি হলেও আগের ও পরের বার্তা নিরাপদ।
 
</details>
 
<details>
<summary>🆕 Key rotation</summary>
 
নিয়মিত key বদলানো।
 
</details>
 
<details>
<summary>🆕 Metadata minimization</summary>
 
কে কার সাথে কথা বলে সেই তথ্যও কম রাখা।
 
</details>
 
<details>
<summary>🆕 Safety number / key verification</summary>
 
অন্য পক্ষের key সঠিক কিনা মিলিয়ে দেখা।
 
</details>
 
<details>
<summary>🆕 Zero-knowledge সার্ভার ডিজাইন</summary>
 
সার্ভার যত কম জানে ততই ভালো।
 
</details>
 
<details>
<summary>🆕 নিজে crypto বানিও না</summary>
 
যাচাইকৃত লাইব্রেরি ব্যবহার করো।
 
</details>
 
### Step 49 — Production Readiness
 
<details>
<summary>Automated testing</summary>
 
কোড বদলালে স্বয়ংক্রিয় পরীক্ষা।
 
</details>
 
<details>
<summary>Integration testing</summary>
 
বাস্তব ডেটাবেসসহ সম্পূর্ণ ফ্লো পরীক্ষা।
 
</details>
 
<details>
<summary>Load testing</summary>
 
অনেক ব্যবহারকারীতে সিস্টেম টিকে কিনা।
 
</details>
 
<details>
<summary>Security review</summary>
 
কোড ও আর্কিটেকচারের নিরাপত্তা পর্যালোচনা।
 
</details>
 
<details>
<summary>Performance profiling</summary>
 
ধীর অংশ খোঁজা ও ঠিক করা।
 
</details>
 
<details>
<summary>Deployment</summary>
 
নির্ভরযোগ্য ডিপ্লয় প্রক্রিয়া।
 
</details>
 
<details>
<summary>Monitoring</summary>
 
চালু অবস্থায় নজরদারি ও সতর্কতা।
 
</details>
 
<details>
<summary>Backup and recovery strategy</summary>
 
ডেটা হারালে ফিরিয়ে আনার পরিকল্পনা।
 
</details>
 
<details>
<summary>🆕 Staging environment</summary>
 
প্রোডাকশনের মতো পরিবেশে আগে যাচাই।
 
</details>
 
<details>
<summary>🆕 Rollback পরিকল্পনা</summary>
 
সমস্যা হলে দ্রুত আগের অবস্থায় ফেরা।
 
</details>
 
<details>
<summary>🆕 Backup restore drill</summary>
 
ব্যাকআপ আসলেই কাজ করে কিনা নিয়মিত পরীক্ষা।
 
</details>
 
<details>
<summary>🆕 Runbook ও incident response</summary>
 
সমস্যা হলে কী করতে হবে তার লিখিত নির্দেশ।
 
</details>
 
<details>
<summary>🆕 SLO / SLI</summary>
 
সেবার মান কত তা সংখ্যা দিয়ে ঠিক করা।
 
</details>
 
<details>
<summary>🆕 Penetration test checklist</summary>
 
আক্রমণকারীর চোখে পরীক্ষা।
 
</details>
 
<details>
<summary>🆕 Chaos / failure testing</summary>
 
ইচ্ছাকৃত ব্যর্থতা এনে সিস্টেমের সহনশীলতা যাচাই।
 
</details>
 
<details>
<summary>🆕 API ও architecture ডকুমেন্টেশন</summary>
 
ভবিষ্যতের জন্য লেখা রাখা।
 
</details>
 
<details>
<summary>🆕 Dependency ও license audit</summary>
 
ব্যবহৃত crate-এর নিরাপত্তা ও লাইসেন্স যাচাই।
 
</details>
 
---
 
## PHASE 10 — Bonus: Ecosystem & Beyond
 
> এই Phase নতুন যোগ করা হয়েছে। Durgam Backend শেষ করার পর Rust-এর বাকি জগৎ চেনার জন্য।
 
### Step 50 — Everyday Crates
 
<details>
<summary>🆕 <code>clap</code></summary>
 
সুন্দর CLI টুল বানানো।
 
```rust
#[derive(Parser)]
struct Cli { name: String }
```
 
</details>
 
<details>
<summary>🆕 <code>reqwest</code></summary>
 
HTTP ক্লায়েন্ট, অন্য API কল করতে।
 
</details>
 
<details>
<summary>🆕 <code>chrono</code> ও <code>time</code></summary>
 
তারিখ-সময় নিয়ে কাজ।
 
</details>
 
<details>
<summary>🆕 <code>regex</code></summary>
 
টেক্সটে pattern খোঁজা।
 
</details>
 
<details>
<summary>🆕 <code>itertools</code></summary>
 
iterator-এর বাড়তি সুবিধা।
 
</details>
 
<details>
<summary>🆕 <code>rand</code></summary>
 
এলোমেলো মান।
 
</details>
 
<details>
<summary>🆕 <code>once_cell</code> / <code>LazyLock</code></summary>
 
lazy global মান।
 
</details>
 
<details>
<summary>🆕 <code>serde_json</code> ও <code>serde_yaml</code></summary>
 
JSON/YAML সামলানো।
 
</details>
 
<details>
<summary>🆕 <code>bytes</code></summary>
 
নেটওয়ার্ক বাইট নিয়ে দক্ষ কাজ।
 
</details>
 
<details>
<summary>🆕 crates.io ও lib.rs থেকে ভালো crate বাছাই</summary>
 
ডাউনলোড সংখ্যা, শেষ আপডেট, ডকুমেন্টেশন দেখে।
 
</details>
 
**Practice:**
 
- 🆕 `clap` ও `reqwest` দিয়ে একটি CLI weather/currency টুল
 
### Step 51 — gRPC & Protocol Buffers
 
<details>
<summary>🆕 Protocol Buffers (<code>.proto</code>)</summary>
 
বাইনারি ও টাইপ-নিরাপদ ডেটা ফরম্যাট।
 
</details>
 
<details>
<summary>🆕 <code>tonic</code> ও <code>prost</code></summary>
 
Rust-এ gRPC সার্ভার/ক্লায়েন্ট।
 
</details>
 
<details>
<summary>🆕 Unary ও streaming RPC</summary>
 
একটি অনুরোধ-একটি উত্তর, বা প্রবাহ।
 
</details>
 
<details>
<summary>🆕 gRPC বনাম REST কখন</summary>
 
মাইক্রোসার্ভিসে gRPC ভালো, ব্রাউজারের জন্য REST সহজ।
 
</details>
 
<details>
<summary>🆕 Interceptor (middleware)</summary>
 
auth ও logging যোগ করা।
 
</details>
 
### Step 52 — Redis, Brokers & Real-time Scale
 
<details>
<summary>🆕 Redis ডেটা টাইপ</summary>
 
string, hash, list, set, sorted set, stream।
 
</details>
 
<details>
<summary>🆕 Redis দিয়ে session ও rate limit</summary>
 
দ্রুত TTL-ভিত্তিক ডেটা।
 
</details>
 
<details>
<summary>🆕 Redis Pub/Sub</summary>
 
একাধিক সার্ভারে বার্তা ছড়ানো।
 
</details>
 
<details>
<summary>🆕 RabbitMQ (<code>lapin</code>)</summary>
 
নির্ভরযোগ্য কাজের queue।
 
</details>
 
<details>
<summary>🆕 Kafka (<code>rdkafka</code>) / NATS</summary>
 
বড় স্কেলের event streaming।
 
</details>
 
<details>
<summary>🆕 Horizontal scaling ও sticky session</summary>
 
একাধিক সার্ভারে WebSocket চালানো।
 
</details>
 
### Step 53 — Cryptography Crates in Practice
 
<details>
<summary>🆕 RustCrypto পরিবার (<code>sha2</code>, <code>hmac</code>, <code>aes-gcm</code>, <code>chacha20poly1305</code>)</summary>
 
যাচাইকৃত crypto crate।
 
</details>
 
<details>
<summary>🆕 <code>ring</code></summary>
 
দ্রুত ও অডিট করা বিকল্প crypto লাইব্রেরি।
 
</details>
 
<details>
<summary>🆕 <code>ed25519-dalek</code> ও <code>x25519-dalek</code></summary>
 
সই ও key exchange।
 
</details>
 
<details>
<summary>🆕 <code>argon2</code> ও <code>hkdf</code></summary>
 
password hashing ও key derivation।
 
</details>
 
<details>
<summary>🆕 <code>zeroize</code> ও <code>subtle</code></summary>
 
মেমরি মুছে ফেলা ও constant-time তুলনা।
 
</details>
 
<details>
<summary>🆕 <code>rand_core::OsRng</code></summary>
 
নিরাপদ randomness।
 
</details>
 
<details>
<summary>🆕 নিজে crypto বানানোর ঝুঁকি</summary>
 
সবসময় প্রমাণিত প্রোটোকল ও লাইব্রেরি।
 
</details>
 
### Step 54 — WebAssembly, Native Bindings & Other Domains
 
<details>
<summary>🆕 WebAssembly (<code>wasm-bindgen</code>, <code>wasm-pack</code>)</summary>
 
Rust কোড ব্রাউজারে চালানো।
 
</details>
 
<details>
<summary>🆕 Next.js/Node-এ Rust (<code>napi-rs</code>)</summary>
 
JavaScript প্রজেক্টে দ্রুত Rust মডিউল।
 
</details>
 
<details>
<summary>🆕 Tauri</summary>
 
Rust দিয়ে হালকা desktop অ্যাপ।
 
</details>
 
<details>
<summary>🆕 Embedded Rust পরিচিতি</summary>
 
microcontroller-এ Rust।
 
</details>
 
<details>
<summary>🆕 Game development (<code>bevy</code>)</summary>
 
Rust-এর জনপ্রিয় গেম ইঞ্জিন।
 
</details>
 
<details>
<summary>🆕 CLI টুল প্রকাশ</summary>
 
`cargo install` করা যায় এমন টুল বানিয়ে crates.io-তে দেওয়া।
 
</details>
 
### Step 55 — Open Source, Community & Career
 
<details>
<summary>🆕 অন্যের কোড পড়া</summary>
 
popular crate (যেমন `axum`, `tokio`) এর সোর্স পড়ার অভ্যাস।
 
</details>
 
<details>
<summary>🆕 Open source-এ প্রথম contribution</summary>
 
`good first issue` ট্যাগ দেখে ছোট দিয়ে শুরু।
 
</details>
 
<details>
<summary>🆕 Rust RFC প্রক্রিয়া</summary>
 
ভাষা কীভাবে পরিবর্তিত হয় তা জানা।
 
</details>
 
<details>
<summary>🆕 <i>This Week in Rust</i></summary>
 
সাপ্তাহিক খবর ও crate আপডেট।
 
</details>
 
<details>
<summary>🆕 Community (Rust Forum, Discord, Reddit)</summary>
 
প্রশ্ন করা ও শেখা।
 
</details>
 
<details>
<summary>🆕 Portfolio ও blog</summary>
 
শেখা বিষয় লিখে প্রকাশ।
 
</details>
 
<details>
<summary>🆕 Standard library-র সোর্স পড়া</summary>
 
কীভাবে `Vec`, `HashMap` তৈরি তা বোঝা।
 
</details>
 
> **Phase 10 Completion Project:**
> Publish a small CLI tool to crates.io, then add Redis caching and a gRPC or WebSocket service to Durgam Backend.
 
---
 
## OFFICIAL LEARNING RESOURCES
 
এগুলোই হবে আমাদের মূল Study Materials। সবকিছু একসঙ্গে পড়ার প্রয়োজন নেই। সংশ্লিষ্ট Phase অনুযায়ী ব্যবহার করবে।
 
### 1. The Rust Programming Language — Main Book
 
<https://doc.rust-lang.org/book/>
 
মূল Learning Path। শুরু থেকে Advanced Language Concepts পর্যন্ত পড়বে।
 
### 2. Rustlings — Hands-on Exercises
 
<https://github.com/rust-lang/rustlings>
 
প্রতিটি Concept শেখার পর Exercises করবে।
 
### 3. Rust By Example
 
<https://doc.rust-lang.org/rust-by-example/>
 
কোডের উদাহরণ দেখে শেখার জন্য।
 
### 4. The Rust Standard Library
 
<https://doc.rust-lang.org/std/>
 
Standard Library-এর API এবং Data Structures বুঝতে।
 
### 5. The Rust Reference
 
<https://doc.rust-lang.org/reference/>
 
Language Features-এর বিস্তারিত Technical Reference।
 
### 6. The Cargo Book
 
<https://doc.rust-lang.org/cargo/>
 
Package Management, Dependencies এবং Workspaces।
 
### 7. The Async Book
 
<https://rust-lang.github.io/async-book/>
 
Async Rust এবং Futures বোঝার জন্য।
 
### 8. Tokio Documentation
 
<https://tokio.rs/>
 
Professional Async Backend Development-এর জন্য।
 
### 9. Axum Documentation
 
<https://docs.rs/axum/latest/axum/>
 
Rust Backend API Development-এর জন্য।
 
### 10. SQLx Documentation
 
<https://docs.rs/sqlx/latest/sqlx/>
 
Database Integration-এর জন্য।
 
### 🆕 বাড়তি রিসোর্স
 
নিচেরগুলো রিভিউয়ের সময় যোগ করা হয়েছে:
 
| # | রিসোর্স | কীসের জন্য |
|---|---|---|
| 11 | [Rust Playground](https://play.rust-lang.org/) | ইনস্টল ছাড়াই ব্রাউজারে কোড চালানো |
| 12 | [Comprehensive Rust (Google)](https://google.github.io/comprehensive-rust/) | দ্রুত ও গোছানো কোর্স |
| 13 | [Exercism — Rust Track](https://exercism.org/tracks/rust) | অনুশীলন ও মেন্টরিং |
| 14 | [Rust Cookbook](https://rust-lang-nursery.github.io/rust-cookbook/) | সাধারণ কাজের তৈরি উদাহরণ |
| 15 | [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) | ভালো API ডিজাইন |
| 16 | [The Rustonomicon](https://doc.rust-lang.org/nomicon/) | Unsafe Rust-এর গভীরে |
| 17 | [The Rust Performance Book](https://nnethercote.github.io/perf-book/) | গতি বাড়ানোর কৌশল |
| 18 | [Tokio Tutorial](https://tokio.rs/tokio/tutorial) | ধাপে ধাপে Tokio |
| 19 | [Axum Examples](https://github.com/tokio-rs/axum/tree/main/examples) | বাস্তব Axum উদাহরণ |
| 20 | [Zero To Production In Rust](https://www.zero2prod.com/) | প্রোডাকশন মানের Rust backend বই |
| 21 | [Learn Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) | Ownership ও smart pointer গভীরভাবে |
| 22 | [crates.io](https://crates.io/) ও [lib.rs](https://lib.rs/) | crate খোঁজা |
| 23 | [RustSec Advisory Database](https://rustsec.org/) | নিরাপত্তা ত্রুটির তালিকা |
| 24 | [This Week in Rust](https://this-week-in-rust.org/) | সাপ্তাহিক খবর |
 
---
 
## 📝 Review Notes — কী কী যোগ হয়েছে
 
মূল রোডম্যাপের সব লেখা অপরিবর্তিত আছে। রিভিউয়ের সময় শুধু নিচের জিনিসগুলো **যোগ** করা হয়েছে:
 
- মোট **55টি Step**, মোট **798টি টপিক**, যার মধ্যে **373টি** 🆕 নতুন।
- প্রতিটি টপিকের জন্য ক্লিক করলে খোলে এমন ব্যাখ্যা।
- Phase 01-এ Cargo basics, `main` function ও comments-এর মতো একদম শুরুর বিষয়।
- Phase 04-05-এ `anyhow`/`thiserror`, standard traits, custom iterator, `Weak`, `Cow`, doc tests।
- Phase 06-এ `join!`, `select!`, `spawn_blocking`, `tokio::sync`, `Semaphore`, `rayon`।
- Phase 07-এ `rustup`, `cargo audit`, `criterion`, flamegraph, typestate pattern।
- Phase 08-এ OWASP, refresh token, OAuth2, `tower-http`, `sqlx-cli`, Docker multi-stage, observability।
- Phase 09-এ Ed25519, BIP-39, delivery receipts, Double Ratchet, forward secrecy, runbook।
- নতুন **Phase 10 (Bonus)**: দৈনন্দিন crate, gRPC, Redis ও message broker, crypto crate, WebAssembly, open source।
- বাড়তি Learning Resources।
 
---
 
<p align="center">Happy Learning, Happy Rusting! 🦀</p>
