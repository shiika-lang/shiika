## [v0.10.1](https://github.com/shiika-lang/shiika/compare/v0.10.0...v0.10.1) - 2026-12-26

- Fix class-level instance variables by @yhara in https://github.com/shiika-lang/shiika/pull/628
- Unbox Int and Bool by @yhara in https://github.com/shiika-lang/shiika/pull/629
- Lower sync Void methods to `ret void` by @yhara in https://github.com/shiika-lang/shiika/pull/630
- change: Use `break` to escapes from a fn by @yhara in https://github.com/shiika-lang/shiika/pull/631
- Add variance checking and type parameter upper bounds by @yhara in https://github.com/shiika-lang/shiika/pull/632
- chore: Add more source locations to compiler diagnostics by @yhara in https://github.com/shiika-lang/shiika/pull/634
- fix: Do not generate setters for readonly instance variables by @yhara in https://github.com/shiika-lang/shiika/pull/635
- fix: Inherit wtable columns from superclasses by @yhara in https://github.com/shiika-lang/shiika/pull/637
- Merge v0.10 into main by @yhara in https://github.com/shiika-lang/shiika/pull/639
- fix: Use declared ABI for module method calls by @yhara in https://github.com/shiika-lang/shiika/pull/640
- feat(lang): Prerequisite modules (module M1 : M2) by @yhara in https://github.com/shiika-lang/shiika/pull/641
- chore: use direnv for git worktree by @yhara in https://github.com/shiika-lang/shiika/pull/642
- Unbox Float values in compiler and Rust FFI by @yhara in https://github.com/shiika-lang/shiika/pull/646
- feat: Add `Object#identical?` by @yhara in https://github.com/shiika-lang/shiika/pull/643
- feat(type): Add `Self` type in modules by @yhara in https://github.com/shiika-lang/shiika/pull/644
- feat: Replace `Self` in method lookup by @yhara in https://github.com/shiika-lang/shiika/pull/647
- feat: Handle `Self` of methods called on module-typed values by @yhara in https://github.com/shiika-lang/shiika/pull/648
- feat: Disallow module types for typarams bounded by a module using `Self` by @yhara in https://github.com/shiika-lang/shiika/pull/649
- feat(core): Add Equatable, Comparable and Hashable modules by @yhara in https://github.com/shiika-lang/shiika/pull/650
- change(lang): Declare Rust-implemented methods with `native def` by @yhara in https://github.com/shiika-lang/shiika/pull/651
- change(lang): Implement modules with `implement` blocks by @yhara in https://github.com/shiika-lang/shiika/pull/652
- feat(lang): Add conditional methods with `when` blocks by @yhara in https://github.com/shiika-lang/shiika/pull/653
- change(core): Remove `Object#==`, `Object#<` etc. and `Object#hash` by @yhara in https://github.com/shiika-lang/shiika/pull/654
- feat(lang): Add conditional conformance (`implement` in `when`) by @yhara in https://github.com/shiika-lang/shiika/pull/656
- fix: Box immediate args when calling inherited generic initializer by @yhara in https://github.com/shiika-lang/shiika/pull/657
- perf: Lower Int, Float, and Bool comparisons to MIR intrinsics by @yhara in https://github.com/shiika-lang/shiika/pull/655
- fix: Don't let argument types overwrite receiver's class type arguments by @yhara in https://github.com/shiika-lang/shiika/pull/658
- fix: Resolve class type arguments inside blocks via captured self by @yhara in https://github.com/shiika-lang/shiika/pull/659
- fix: Give lvar declarations/assignments their value in MIR by @yhara in https://github.com/shiika-lang/shiika/pull/660
- fix: Create threads via GC_pthread_create by @yhara in https://github.com/shiika-lang/shiika/pull/661
- fix(lang): allow assigning a subtype value to an ivar by @yhara in https://github.com/shiika-lang/shiika/pull/668
- feat(lang): allow type annotation on ivar declaration by @yhara in https://github.com/shiika-lang/shiika/pull/671
- feat(lang): allow type annotation on lvar declaration by @yhara in https://github.com/shiika-lang/shiika/pull/672
- feat(core): add IO::Writable, IO::STDOUT and IO::STDERR by @yhara in https://github.com/shiika-lang/shiika/pull/673
- fix: Get module type arguments via the wtable in module methods by @yhara in https://github.com/shiika-lang/shiika/pull/662

## [v0.10.1](https://github.com/shiika-lang/shiika/compare/v0.9.1...v0.10.1) - 2026-10-24

This is the first release with the new runtime for concurrency (#545, #587). v0.10.x will have features to use it (spawning new tasks, etc.)

- Breaking changes
  - Classes are now `final` by default (#577). Use `base class` for inheritable classes.
- Setup
  - Upgrade LLVM to 18 (#591)
- Feat
    - impl. Result#try! by @yhara in https://github.com/shiika-lang/shiika/pull/520

And many contributions:

- Empty args compiler crash  by @EruEri in https://github.com/shiika-lang/shiika/pull/516
- treat '\r' as space in lexer by @aisk in https://github.com/shiika-lang/shiika/pull/526
- Specify in install.md to use the latest version of rust by @yamakoud in https://github.com/shiika-lang/shiika/pull/528
- [NITS] remove trailing spaces by @yamakoud in https://github.com/shiika-lang/shiika/pull/529
- Issue 519 method arg check by @yamakoud in https://github.com/shiika-lang/shiika/pull/527
- define Math as a module instead of class by @aisk in https://github.com/shiika-lang/shiika/pull/524
- add basic support to run ci on mac by @aisk in https://github.com/shiika-lang/shiika/pull/533
- Update .gitignore path /tests/data/hello.txt -> /tests/tmp/hello.txt by @yamakoud in https://github.com/shiika-lang/shiika/pull/535
- Handle semicolon properly by @yamakoud in https://github.com/shiika-lang/shiika/pull/534
- Remove CharType::Separator and add CharType::Newline, CharType::Semicolon by @yamakoud in https://github.com/shiika-lang/shiika/pull/537
- Develop environment in Docker container by @yamakoud in https://github.com/shiika-lang/shiika/pull/541
- Allow a line starts with dot for test case 1 by @yamakoud in https://github.com/shiika-lang/shiika/pull/542
- Update develop-in-docker-container.md by @yamakoud in https://github.com/shiika-lang/shiika/pull/543
- Ban semicolon after binary op by @yamakoud in https://github.com/shiika-lang/shiika/pull/546
- Refactor: implementation for starts with dot by @yamakoud in https://github.com/shiika-lang/shiika/pull/549
- Add test case 4 by @yamakoud in https://github.com/shiika-lang/shiika/pull/550
- Parse unary plus by @yamakoud in https://github.com/shiika-lang/shiika/pull/560
- Fix unclear compile error when clang not exist by @aisk in https://github.com/shiika-lang/shiika/pull/615
- Don't panic on an invalid number literal by @aisk https://github.com/shiika-lang/shiika/pull/625

## v0.9.1 (2023-09-15)

- Setup
  - Upgrade to llvm-16 (#507)
- Syntax
  - feat: Allow omitting type arguments on .new and method-wise type arguments (#491, #492, #493)
  - fix: `if` and `while` now makes a local variable scope (#388 - Thank you @EruEri!)
- Library
  - new: `Object#sleep`, `Shiika::Internal::Memory.force_gc` (#498)
  - new: `File.open`, `Readable` (#496)

## v0.8.0 (2023-04-25)

- Breaking changes
  - Require `let` for variable declaration (#418)
- Syntax
  - feat: Method call with keyword arguments (#464)
  - feat: Default value for method arguments (#469)
  - feat: Add syntax to call a function stored in ivar (#420)
- Library
  - new: `Object#gets` (#457), `Random` (#456), `File.read`, `File.write` (#450)
- Other
  - feat: Windows support (#449)
  - feat: `SHIIKA_ROOT` to specify builtin path (#461)
  - bug fixes

## v0.7.1 (2022-11-04)

- Syntax
  - feat: Method type parameter inference (#415)
  - feat: Block parameter type inference (#389)
  - feat: Class-level initialize (#392)
  - feat: Allow bool/float/string literal in pattern match (#383)
- Library
  - feat: `Time` class (#413)
  - feat: String#chars supports emojis (#375, #377)
- Other
  - feat: Show backtrace on panic if `RUST_BACKTRACE=1` is set (#386)
  - feat: Support stable Rust (#370)
  - feat: Show source location on some errors (#367, etc.)
  - bug fixes

## v0.7.0 (2022-07-12)

- feat: Modules (#346)
- feat: require (#366)
- Breaking change: Renamed `build_corelib` subcommand to `build-corelib`
- Breaking change: Replace `!` with `not` (#351)
- Breaking change: Remove conditional operator (`? :`) (#357)
- feat: Object#unsafe_cast (#363)
- feat: Added many core methods

## v0.6.1 (2022-03-02)

- Breaking change: `Int#/` now returns Float (#331)

## v0.6.0 (2022-02-27)

- feat: Basic pattern matching (#306)
- feat: Class alias (#296)
- misc: Added class Metaclass (#301)
- internal: Split the compiler into several crates under lib/* (#316)
- feat: `Object#class` (#299), `Float#to_s` (#320), etc.
- Breaking change: Renamed `is_empty` to `empty?`, etc. (#315)
- Breaking change: Renamed `Hash` to `Dict` (#321)
- Breaking change: Renamed `Int#&` to `Int#and`, etc. (#329)

## v0.5.5 (2021-07-12)

- Breaking change: Changed build process (see README) (#280, #284)
- feat: Enums (#142)
- feat: Inheritance from generic class (#287)
- feat: Relative reference of constants (#285) and type names (#291)

## v0.5.4 (2021-04-04)

- Breaking change: Moved repository to shiika-lang/shiika. Also renamed
  branch `master` to `main`
- Breaking change: Removed `Fn#call`. Use `f()` instead (#269)
- Breaking change: Removed `&&/||`. Use `and/or` instead (#278)
- feat: Generic methods like `Array<T>#map<U>` (#237)
- feat: `return` (#263)
- feat: `Array#[]`, `[]=` now accepts negative index (f3898fa)
- feat: `Class#inspect` now works (#247)
- feat: When `if` branches has different type, the type of `if` is the
  nearest common ancestor of them (#274)
- feat: Added more methods

## v0.5.3 (2021-01-11)

- feat: Added many methods
- feat: Impl. `Array<T>.new` (#222)
- feat: if/unless modifier (#61)
- feat: String interpolation (#218)
- feat: Support `initialize(@a: Int)` like Crystal (#211)
- feat: class Hash (#232)
- feat: Refine backtrace (f56eabe)
- misc: Upgrade to LLVM 9 (#219)
- fixes: #179, b00ce1c, #226, #230, #234

## v0.5.2 (2020-12-27)

- Breaking change: Rename `Array#nth` to `Array#[]` (#155)
- feat: Added many methods
- feat: `\n`, etc. (#190)
- feat: Int is now 64bit (#198)
- feat: Better parse error (1262091)
- feat: elsif (#201)
- fixes: #183, #184, #194, #196, #197, #199, #200, #214

## v0.5.1 (2020-12-04)

- feat: Block syntax (#173)
- feat: `-=`, etc. (#165)
- fixes: #176 #175 

## v0.5.0 (2020-11-06)

- feat: Virtual methods (#166)
- feat: `p` and `inspect` (#168)
- feat: `+=` (#163)
- feat: `panic`, `exit` (#162)

## v0.4.0 (2020-09-06)

- feat: [Anonymous function](https://github.com/shiika-lang/shiika/projects/2)
- feat: Now you don't need Ruby to build shiika (#148)
- fixes: #130 #138

## v0.3.0 (2020-07-28)

- feat: Array literal (#84)
- feat: Basic generics like Array#first (#101)
- fixes: #113 #114 #118

## v0.2.5 (2020-05-29)

- feat: Automatically define getters/setters for instance variables (#44)
- feat: Specify superclass (#70)
  - Inherit superclass ivars (#73)
- feat: Inner class definition (#69)
- feat: `unless` (#66)
- fixes: #68 #62 #55
- chore: Update inkwell (#65)

## v0.2.4 (2020-05-06)

- New example: ray
- feat: Mutable ivar (#45)
- feat: Class#name (#33)
- feat: Logical operators (#16)
- Bug fixes, add some methods

## v0.2.3 (2020-03-19)

- New examples: mandel, hello
- feat: String literal and `puts` (#9)
- feat: Support `if` with multiple stmts (#4)
- fix: Parse a*b*c (#5)

## v0.2.2 (2019/12/17)

- feat: shiika compile, shiika run
- feat: while expression

## v0.2.1 (2019/11/06)

- New example: fib
- feat: One-line comment
- feat: Add some operators
- feat: Constant

## v0.2.0 (2019/07/17)

- Started reimplementation with Rust

## v0.1.3 (2019-05-20)

- `-> Void` is now optional
- Type checker: supports inheritance

## v0.1.2 (2018-06-16)

- Array literal

## v0.1.1 (2018-06-13)

- varargs
- Array class

## v0.1.0 (2018-06-07)

- Basic generics

## v0.0.2 (2017-12-19)

- ivar reference

## v0.0.1 (2017-12-17)

- instance creation

## v0.0.0 (2017-11-09)

- initial commit
