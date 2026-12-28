#!/bin/sh
# sh check-logical-events.sh ../atto-os-volucro ../tenant-vm.rs
# Use local checkouts. No credentials or cross-organization downloads.
set -eu
os=${1:?path to atto-os-volucro}
vm=${2:?path to tenant-vm.rs}/crates
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
build() {
    name=$1
    source_file=$2
    shift 2
    rustc --edition 2021 --crate-type lib --crate-name "$name" "$source_file" --out-dir "$out" -L "$out" "$@"
}
build atto_os_volucro "$os/src/lib.rs"
build vm_domain "$vm/vm-domain/src/lib.rs"
build vm_scheduler "$vm/vm-scheduler/src/lib.rs" --extern vm_domain="$out/libvm_domain.rlib"
rustc --edition 2021 --test "$(dirname "$0")/logical_events.rs" -L "$out" \
    --extern atto_os_volucro="$out/libatto_os_volucro.rlib" \
    --extern vm_domain="$out/libvm_domain.rlib" \
    --extern vm_scheduler="$out/libvm_scheduler.rlib" -o "$out/events"
"$out/events"
