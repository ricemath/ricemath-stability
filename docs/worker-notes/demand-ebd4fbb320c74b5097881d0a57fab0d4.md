Gate failed: the package had runtimes/linux-x64/native/linux-x64/native/lib... (RecursiveDir doubled).
Fix: PackagePath in csharp/src/RiceMath.Stability.csproj now names the full file path.
Checked with a dummy library under target/scratch: the package holds runtimes/linux-x64/native/libricemath_stability_capi.so.
Full gate not run here (the service runs it).
