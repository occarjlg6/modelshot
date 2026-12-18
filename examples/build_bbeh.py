"""Reproduce the Modelshot BBEH selection from an offline checkout. Python 3.11+."""
import argparse
import hashlib
import json
from pathlib import Path

REVISION = "80d12ca916b7158f22293fcf3144f4d3d854d4be"
FILES = {
    "multistep_arithmetic": "47207086cd2afe74df9968172d24134c82af8c666144092f04e4c1ebad8cf3d2",
    "spatial_reasoning": "e77986b73e0ed15b5f950978b7758f55311b4d50e7215961084b126e4d960cb7",
    "temporal_sequence": "55f6711d3d76925acb5d2fffdc1947e0e7186c686f0a343598394a57df6c7c6e",
}


def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


def build(root, seed):
    families, ids, notices = [], [], []
    for skill, expected in FILES.items():
        raw = (root / "bbeh" / "benchmark_tasks" / ("bbeh_" + skill) / "task.json").read_bytes()
        if hashlib.sha256(raw).hexdigest() != expected:
            raise ValueError(f"Unknown source revision for {skill}")
        data = json.loads(raw)
        if data["canary"] not in notices:
            notices.append(data["canary"])
        examples = data["examples"]

        def priority(i):
            return hashlib.sha256(f"{seed}/{skill}/{i}".encode()).digest()

        for i in sorted(range(len(examples)), key=priority)[:10]:
            example = examples[i]
            ids.append(f"{skill}-{i}")
            families.append(dict(category="reasoning", skill=skill, difficulty=3,
                                 rubric=dict(type="bbeh_v1"),
                                 variants=[dict(prompt=example["input"], reference=example["target"],
                                                rationale=f"BBEH {skill} reference at zero-based index {i}. Apply BBEH v1 final-answer rules.")]))
    meta = dict(schema=1, fixed=True,
                author="Copyright 2025 Google LLC. Kazemi et al. (2025), arXiv:2502.19187. Spatial reasoning builds on Yamada et al. (2023), arXiv:2310.14540.",
                source="https://github.com/google-deepmind/bbeh/tree/" + REVISION + " · " + " ".join(notices),
                license="CC BY 4.0 https://creativecommons.org/licenses/by/4.0/ · Selected and repackaged by Modelshot. Original inputs and targets unchanged.",
                selection="Modelshot subset, unofficial. First 10 per skill by SHA-256 of seed/skill/index (zero-based). Design level 3 assigned locally.",
                seed=seed, ids=ids)
    pack = dict(name="BBEH-Modelshot-30", version="1", families=families)
    meta["sha256"] = hashlib.sha256(compact([*pack.values(), list(meta.values())])).hexdigest()
    return compact(dict(**pack, manifest=meta))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--seed", type=int, default=42)
    args = parser.parse_args()
    if not 0 <= args.seed < 2**64:
        parser.error("Seed must be an unsigned 64-bit integer")
    result = build(args.checkout, args.seed)
    with args.destination.open("xb") as file:
        file.write(result)
