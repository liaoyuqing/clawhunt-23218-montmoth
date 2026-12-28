# Third party notices

## Summary

This package contains no third party source code. It declares no runtime
dependency and it vendors nothing. The notices below cover the tools that were
used to build and to run the task, which are not distributed with the package.

## Not distributed with this package

### Rust toolchain

The task environment is built on the official Rust distribution image
`rust:1.83.0-bookworm`.

* Project: https://www.rust-lang.org
* License: dual licensed under the MIT license and the Apache license 2.0
* Components used: the Rust compiler, Cargo, Clippy and rustfmt

The toolchain is not redistributed in this package. It is pulled by the
container build, exactly as described in `environment/Dockerfile`.

### Debian base system

The base system is Debian GNU/Linux 12 (bookworm).

* Project: https://www.debian.org
* License: the individual packages carry their own licenses, which are listed
  in the base image
* Components used: the core system plus the Python 3 standard library, which
  the verifier uses

The base system is not redistributed in this package.

### Python standard library

The verifier and the scenario generator use only the Python standard library,
namely `argparse`, `hashlib`, `json`, `os`, `pathlib`, `random`,
`re`, `shutil`, `statistics`, `subprocess`, `sys` and `time`.

* Project: https://www.python.org
* License: the Python Software Foundation License

No third party Python package is required and no third party Python package is
distributed.

## Licence compatibility

All components that the package links against are either permissively licensed
or belong to the Python standard library. The MIT license of this package is
compatible with all of them.

## Attribution

The Montgomery and Barrett reduction techniques and the window exponentiation
methods are classical published algorithms. They are named in the
documentation of the task so that a solver can read the original literature.
No text or code of those publications is reproduced in this package.
