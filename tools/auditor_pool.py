import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import witness_gen
from witness_gen import BATCH, field, run_generator, write_private

KEY_FIELDS = ["sk", "y_x", "y_y", "vk", "pvk_x", "pvk_y", "dvk"]


def points(scalars):
    original = witness_gen.circuit_params
    witness_gen.circuit_params = lambda circuit: KEY_FIELDS if circuit == "keys" else original(circuit)
    try:
        out = []
        for start in range(0, len(scalars), BATCH):
            chunk = scalars[start:start + BATCH]
            for row in run_generator("keys", [[k, 1, 1] for k in chunk], f"auditor_pool_{start}"):
                out.append(f"{int(row[1], 0):064x}{int(row[2], 0):064x}")
        return out
    finally:
        witness_gen.circuit_params = original


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--first-id", type=int, required=True)
    parser.add_argument("--count", type=int, required=True)
    parser.add_argument("--private", required=True)
    parser.add_argument("--public", required=True)
    args = parser.parse_args()
    if args.first_id < 2 or args.count < 1 or args.first_id + args.count > 2**32:
        raise SystemExit("ids must stay within 2..2^32")
    if Path(args.private).exists() or Path(args.public).exists():
        raise SystemExit("output files must be new")
    scalars = [field() for _ in range(args.count)]
    public = points(scalars)
    ids = range(args.first_id, args.first_id + args.count)
    write_private(Path(args.private), json.dumps([{"auditorId": i, "key": hex(k), "point": p} for i, k, p in zip(ids, scalars, public)]))
    Path(args.public).write_text(json.dumps([{"auditorId": i, "point": p} for i, p in zip(ids, public)]))
    print(f"wrote {args.count} keys")


if __name__ == "__main__":
    main()
