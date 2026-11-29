using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Threading;
using System.Threading.Tasks;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;

/// <summary>
/// Runs cargo for the re-vendoring with a cargo home folder of its own (a scratch folder, so that
/// what cargo downloads can be listed afterwards - the proof that no master crate came from
/// crates.io - and the developer's own cache is neither used nor changed).
/// </summary>
internal sealed class CargoRunner
{
    private readonly string _cargoHome;

    /// <summary>
    /// Creates the runner.
    /// </summary>
    /// <param name="cargoHome">The cargo home folder cargo runs with (created).</param>
    public CargoRunner(string cargoHome)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(cargoHome);
        _cargoHome = Path.GetFullPath(cargoHome);
        Directory.CreateDirectory(_cargoHome);
    }

    /// <summary>The cargo home folder cargo runs with.</summary>
    public string CargoHome => _cargoHome;

    /// <summary>
    /// Runs cargo in a folder.
    /// </summary>
    /// <param name="workingDirectory">The folder (the project's).</param>
    /// <param name="arguments">cargo's arguments.</param>
    /// <param name="cancellationToken">Kills cargo.</param>
    /// <returns>The exit code and what cargo wrote.</returns>
    /// <exception cref="MaintenanceException">cargo is not installed.</exception>
    public async Task<CargoRun> RunAsync(string workingDirectory, IReadOnlyList<string> arguments, CancellationToken cancellationToken)
    {
        Exception notFound = null;
        foreach (var cargo in Candidates())
        {
            var start = new ProcessStartInfo(cargo)
            {
                WorkingDirectory = workingDirectory,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                UseShellExecute = false,
            };
            foreach (var argument in arguments)
            {
                start.ArgumentList.Add(argument);
            }

            start.Environment["CARGO_HOME"] = _cargoHome;
            start.Environment["CARGO_TERM_COLOR"] = "never";
            start.Environment.Remove("CARGO_TARGET_DIR");
            Process process;
            try
            {
                process = Process.Start(start);
            }
            catch (Win32Exception exception)
            {
                notFound = exception;
                continue;
            }

            using (process)
            {
                var output = process.StandardOutput.ReadToEndAsync(cancellationToken);
                var error = process.StandardError.ReadToEndAsync(cancellationToken);
                try
                {
                    await process.WaitForExitAsync(cancellationToken).ConfigureAwait(false);
                }
                catch (OperationCanceledException)
                {
                    try
                    {
                        process.Kill(entireProcessTree: true);
                    }
                    catch (InvalidOperationException)
                    {
                        // It ended by itself.
                    }

                    throw;
                }

                return new CargoRun(process.ExitCode, await output.ConfigureAwait(false), await error.ConfigureAwait(false), "cargo " + string.Join(' ', arguments));
            }
        }

        throw new MaintenanceException("cargo was not found (on the PATH or in ~/.cargo/bin); re-vendoring needs it.", notFound);
    }

    private static IEnumerable<string> Candidates()
    {
        yield return "cargo";
        var home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
        if (!string.IsNullOrEmpty(home))
        {
            yield return Path.Combine(home, ".cargo", "bin", OperatingSystem.IsWindows() ? "cargo.exe" : "cargo");
        }
    }
}
