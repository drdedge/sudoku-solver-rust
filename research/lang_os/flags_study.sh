#!/bin/bash
# Flag study, x86-64-v3 (callgrind-able): each variant differs from baseline in ONE setting.
here=$(cd "$(dirname "$0")" && pwd); cd "$here"
run() { # name profile flags...
  name=$1; profile=$2; shift 2
  b=$(./build_variant.sh "$name" x86-64-v3 "$profile" "$@") || { echo "VARIANT $name BUILD FAILED"; return; }
  echo "VARIANT $name profile=$profile flags='$*' size=$(stat -c %s "$b")"
  ./ir3.sh "$b" tdoku_port
}
run base release
run alignloops64 release -C llvm-args=-align-loops=64
run alignloops32 release -C llvm-args=-align-loops=32
run alignfn64 release -C llvm-args=-align-all-functions=6
run alignblocks32 release -C llvm-args=-align-all-nofallthru-blocks=5
run relocstatic release -C relocation-model=static
run crtstatic release -C target-feature=+crt-static
run crtstatic_relocstatic release -C target-feature=+crt-static -C relocation-model=static
run opts opts
run opt2 opt2
run thinlto thinlto
run nolto nolto
run cgu16 cgu16
run unwind unwind
run nopltno release -Z plt=no
run inline500 release -C llvm-args=-inline-threshold=500
run noframe release -C force-frame-pointers=no
run fp release -C force-frame-pointers=yes
