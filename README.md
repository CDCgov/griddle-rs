# griddler

An experimental Rust implementation of "griddle" concepts.

## Getting started

```bash
cargo add --git https://github.com/cdcent/griddle-rs griddler
```

- Skim this document
- Read the examples:
    - [`examples/basic.rs`](examples/basic.rs)
    - [`examples/intervention.rs`](examples/intervention.rs), with nested products
- [crate documentation](https://redesigned-carnival-wn77m6k.pages.github.io/)

## griddles: declarative parameter manipulation

A "griddle" is a declarative statement of combinations of parameters, using union and product operations.

The [Python implementation](https://github.com/CDCgov/pygriddler) focused on parsing a YAML "griddle" into per-simulation JSONs, then moved into supporting in-Python manipulation of "experiments."

This implementation constructs experiments natively in Rust.
Rust's strong typing makes "multiplying" sets of parameters tricky.

## Examples and guide

`#[product]` defines a flat parameter struct and generates its constituent structs from grouped `#[from(...)]` field attributes.
`Experiment<T>` supports union with `+`, Cartesian products with `*`, and typed conversions with `map_into()`.

The complete examples are compiler-checked with `cargo test --examples`:

The [crate documentation](https://docs.rs/griddler) contains the detailed API guide and usage notes.

## Key details

- `#[product]` and `#[from(...)]` define a "product" struct and its constituent "multiplicand" structs.
- `Experiment<T>` is a wrapper around `Vec<T>`.
- `Experiment::<T>::from` and `.into()` construct experiments from vectors of type-`T` structs.
- `Experiment::<T>::from_values` constructs an experiment from a vector of scalar values, for a single-field struct type `T`.
- `experiment.map()` transforms the values while preserving the `Experiment` wrapper.
- `experiment.map_into()` applies a `From` conversion while preserving the wrapper.
- `experiment.into_inner()` returns the vector of structs.
- `Clone` is generated for constituents; additional derives can be requested.
- Derives placed on the product struct are preserved.
- Multiple independent products may be composed; generated names must be unique.

## Admins

- Scott Olesen (CDC/CFA) <ulp7@cdc.gov>

## Disclaimers

### General Disclaimer

This repository was created for use by CDC programs to collaborate on public health related projects in support of the [CDC mission](https://www.cdc.gov/about/cdc/index.html).
GitHub is not hosted by the CDC, but is a third party website used by CDC and its partners to share information and collaborate on software.
CDC use of GitHub does not imply an endorsement of any one particular service, product, or enterprise.

### Public Domain Standard Notice

This repository constitutes a work of the United States Government and is not subject to domestic copyright protection under 17 USC § 105.
This repository is in the public domain within the United States, and copyright and related rights in the work worldwide are waived through the [CC0 1.0 Universal public domain dedication](https://creativecommons.org/publicdomain/zero/1.0/).
All contributions to this repository will be released under the CC0 dedication.
By submitting a pull request you are agreeing to comply with this waiver of copyright interest.

### License Standard Notice

This repository is licensed under Apache-2.0 or later.

This source code in this repository is free: you can redistribute it and/or modify it under the terms of the Apache License, Version 2.0, or (at your option) any later version.

This source code in this repository is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
See the Apache Software License for more details.

You should have received a copy of the Apache Software License along with this program.
If not, see http://www.apache.org/licenses/LICENSE-2.0.html

The source code forked from other open source projects will inherit its license.

### Privacy Standard Notice

This repository contains only non-sensitive, publicly available data and information.
All material and community participation is covered by the [Disclaimer](https://github.com/CDCgov/template/blob/master/DISCLAIMER.md) and [Code of Conduct](https://github.com/CDCgov/template/blob/master/code-of-conduct.md).
For more information about CDC's privacy policy, please visit [http://www.cdc.gov/other/privacy.html](https://www.cdc.gov/other/privacy.html).

### Contributing Standard Notice

Anyone is encouraged to contribute to the repository by [forking](https://help.github.com/articles/fork-a-repo) and submitting a pull request.
(If you are new to GitHub, you might start with a [basic tutorial](https://help.github.com/articles/set-up-git).)
By contributing to this project, you grant a world-wide, royalty-free, perpetual, irrevocable, non-exclusive, transferable license to all users under the terms of the [Apache Software License v2](http://www.apache.org/licenses/LICENSE-2.0.html) or later.

All comments, messages, pull requests, and other submissions received through CDC including this GitHub page may be subject to applicable federal law, including but not limited to the Federal Records Act, and may be archived.
Learn more at <http://www.cdc.gov/other/privacy.html>.

### Records Management Standard Notice

This repository is not a source of government records but is a copy to increase collaboration and collaborative potential.
All government records will be published through the [CDC web site](http://www.cdc.gov).
