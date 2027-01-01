using System.Diagnostics;
using System.Text;

// Run a local executable or a separately configured transport, e.g. ssh with fixed
// arguments. No shell parsing or interpolating untrusted command strings.
if (args.Length < 1)
{
    Console.Error.WriteLine("Usage: ShopClient EXECUTABLE [ARG ...] < transcript.txt");
    return 2;
}
using var input = new MemoryStream();
using var stdin = Console.OpenStandardInput();
var buffer = new byte[4096];
for (int n; (n = await stdin.ReadAsync(buffer)) != 0;)
{
    if (input.Length + n > 65536)
    {
        Console.Error.WriteLine("Input exceeds 64 KiB");
        return 2;
    }
    await input.WriteAsync(buffer.AsMemory(0, n));
}
var start = new ProcessStartInfo(args[0])
{
    UseShellExecute = false, RedirectStandardInput = true,
    RedirectStandardOutput = true, RedirectStandardError = true,
    StandardInputEncoding = new UTF8Encoding(false),
    StandardOutputEncoding = new UTF8Encoding(false),
    StandardErrorEncoding = new UTF8Encoding(false)
};
foreach (var arg in args.Skip(1)) start.ArgumentList.Add(arg);
using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(30));
using var child = new Process { StartInfo = start };
var started = false;
try
{
    if (!child.Start()) return 1;
    started = true;
    var stdout = child.StandardOutput.ReadToEndAsync(timeout.Token);
    var stderr = child.StandardError.ReadToEndAsync(timeout.Token);
    input.Position = 0;
    await input.CopyToAsync(child.StandardInput.BaseStream, timeout.Token);
    child.StandardInput.Close();
    await child.WaitForExitAsync(timeout.Token);
    Console.Write(await stdout);
    Console.Error.Write(await stderr);
    return child.ExitCode;
}
catch (OperationCanceledException)
{
    if (!child.HasExited) child.Kill(entireProcessTree: true);
    Console.Error.WriteLine("Transport timeout: printer outcome unknown; do not retry automatically.");
    return 124;
}
catch (Exception e) when (e is IOException or System.ComponentModel.Win32Exception)
{
    if (started && !child.HasExited) child.Kill(entireProcessTree: true);
    Console.Error.WriteLine("Transport failure; outcome may be unknown.");
    return 1;
}
