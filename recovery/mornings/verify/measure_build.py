"""Wall time, rusage and sampled sum of compiler RSS, in this isolated PID namespace."""
from contextlib import nullcontext
import json, sys, time, resource
from pathlib import Path
import subprocess

def main():
    name, *args = sys.argv[1:]
    path = Path("/out", name)
    start = time.perf_counter()
    stamp = time.time()
    peak_kb = 0
    records = name == "compile" and "--message-format=json-render-diagnostics" in args
    with path.with_suffix(".log").open("w") as log, (
        path.with_suffix(".jsonl").open("x") if records else nullcontext(log)
    ) as stream:
        proc = subprocess.Popen(args, stdout=stream, stderr=log)
        while proc.poll() is None:
            measured = 0
            for f in Path("/proc").glob("[0-9]*/status"):
                try:
                    fields = f.read_text().splitlines()
                    measured += next((int(r.split()[1]) for r in fields if r.startswith("VmRSS:")), 0)
                except (PermissionError, ProcessLookupError, FileNotFoundError):
                    pass
            peak_kb = max(peak_kb, measured)
            time.sleep(0.25)
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    report = dict(start=stamp, seconds=round(time.perf_counter()-start, 3),
                  max_rss_kb=usage.ru_maxrss, peak_sampled_sum_kb=peak_kb, user_s=usage.ru_utime,
                  system_s=usage.ru_stime, exit=proc.returncode, args=args)
    path.with_suffix(".json").write_text(json.dumps(report, indent=2)+"\n")
    print(report)
    print("\n".join(path.with_suffix(".log").read_text().splitlines()[-35:]))
    sys.exit(proc.returncode)
if __name__ == "__main__":
    main()
