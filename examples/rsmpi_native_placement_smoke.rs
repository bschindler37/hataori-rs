//! The `rsmpi_rt_*` smoke built against `rsmpi-native`: rsmpi-rt with the native backend, which
//! binds the libmpi already loaded in the process or, standalone, loads `MPI_NATIVE_LIB` (or a
//! default soname). Linux only for now.
use mpi_native as mpi_api;
#[path = "support/placement_smoke.rs"]
mod placement_smoke;

fn main() {
    println!(
        "MPI_NATIVE_LIB={}",
        std::env::var("MPI_NATIVE_LIB").unwrap_or_default()
    );
    let universe = mpi_native::initialize().expect("MPI must not already be initialized");
    placement_smoke::run(&universe.world());
}
