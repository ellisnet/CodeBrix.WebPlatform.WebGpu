using System;
using System.Collections.Generic;

namespace CodeBrix.WebPlatform.WebGpu.LibraryChecker.Maintenance;

/// <summary>One cargo run: its exit code, what it wrote and its command line.</summary>
/// <param name="ExitCode">The exit code.</param>
/// <param name="Output">What cargo wrote to its standard output.</param>
/// <param name="Error">What cargo wrote to its standard error.</param>
/// <param name="CommandLine">The command line, for messages.</param>
internal sealed record CargoRun(int ExitCode, string Output, string Error, string CommandLine)
{
    /// <summary>True when cargo succeeded.</summary>
    public bool Success => ExitCode == 0;

    /// <summary>cargo's error lines (those starting "error"), or its whole error output.</summary>
    public string ErrorSummary
    {
        get
        {
            var lines = new List<string>();
            var taking = false;
            foreach (var raw in (Error ?? string.Empty).Split('\n'))
            {
                var line = raw.TrimEnd();
                if (line.StartsWith("error", StringComparison.Ordinal))
                {
                    taking = true;
                }
                else if (line.StartsWith("warning", StringComparison.Ordinal))
                {
                    taking = false;
                }

                if (taking && line.Length > 0)
                {
                    lines.Add(line);
                }
            }

            return lines.Count > 0 ? string.Join(Environment.NewLine, lines) : (Error ?? string.Empty).Trim();
        }
    }
}
