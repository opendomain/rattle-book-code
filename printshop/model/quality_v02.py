from pathlib import Path
import sys, subprocess, json, time, platform, statistics, tempfile, os, re
ROOT=Path(__file__).resolve().parents[2]

def run(cmd, **kw):
    return subprocess.run(cmd, check=True, capture_output=True, text=True, **kw)

def benchmark():
    """Measure existing chapter example in dev and optimized modes; no speedup is promised."""
    src=ROOT/'examples/ch20/cost.rs'
    with tempfile.TemporaryDirectory() as t:
        result={"compiler":run(["rustc","-Vv"]).stdout,"machine":platform.platform(),
                "processor":platform.processor(),"logical_cpus":os.cpu_count(),"repetitions":5,
                "workload":"cost.rs (200M iterations; 20k/80k queue operations); asserts equivalent outputs",
                "samples":{}}
        for mode,flags in [("dev",[]),("optimized",["-C","opt-level=3"])]:
            exe=str(Path(t)/mode)
            run(["rustc","--edition","2024",*flags,str(src),"-o",exe])
            samples={}
            for _ in range(5):
                for line in run([exe],timeout=180).stdout.splitlines():
                    label, val=line.rsplit(None,2)[:2]
                    samples.setdefault(label,[]).append(float(val))
            result["samples"][mode]={label:{"samples_ms":values,"median_ms":statistics.median(values),
                                            "min_ms":min(values),"max_ms":max(values)} for label,values in samples.items()}
        print(json.dumps(result,indent=2))

def dotnet():
    # Run the client with actual Rust program on Linux/Windows if the supplied
    # executable is available; the transport tests use Python as a controlled peer.
    import sys
    client=ROOT/'printshop/dotnet-client/ShopClient.csproj'
    run(["dotnet","build",str(client),"--configuration","Release"])
    base=["dotnet","run","--no-build","--configuration","Release","--project",str(client),"--"]
    def probe(code,data=b"",args=()):
        return subprocess.run([*base,sys.executable,"-c",code,*args],input=data,
                              capture_output=True,timeout=75)
    a=probe("import sys;sys.stdout.buffer.write(sys.stdin.buffer.read());sys.stderr.write('peer diagnostic');sys.exit(7)",b"open 4\n")
    assert (a.stdout,a.stderr,a.returncode)==(b"open 4\n",b"peer diagnostic",7),a
    b=probe("raise SystemExit(0)",b"x"*65537)
    assert b.returncode==2 and b"Input exceeds" in b.stderr,b
    c=probe("import time;time.sleep(60)")
    assert c.returncode==124 and b"outcome unknown" in c.stderr,c
    missing=subprocess.run([*base,"nonexistent-version-02-transport"],input=b"",capture_output=True,timeout=35)
    assert missing.returncode==1 and b"Transport failure" in missing.stderr,missing
    if len(sys.argv)>2:
        exe=str(Path(sys.argv[2]).resolve())
        for fixture in sorted((ROOT/'printshop/transcripts').glob('*.txt')):
            got=subprocess.run([*base,exe],input=fixture.read_bytes(),capture_output=True,timeout=35)
            assert got.stdout==fixture.with_suffix('.out').read_bytes(),fixture
            assert got.stderr==b"" and got.returncode==int(fixture.with_suffix('.status').read_text()),fixture
    print("Process transport: exact stdout/stderr/status, size limit, timeout, launch failure passed")

if __name__=="__main__":
    if sys.argv[1:2]==["benchmark"]: benchmark()
    elif sys.argv[1:2]==["dotnet"]: dotnet()
    else: raise SystemExit("usage: quality_v02.py benchmark | dotnet [shop-executable]")
