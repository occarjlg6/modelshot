"""Seal and write one marketplace listing. Standard library only, Python 3.11+.

A listing is a benchmark pack plus the few lines that describe it in the
marketplace. The digest uses the same fields and order as the Rust reader.
"""
import hashlib
import json
from pathlib import Path

LISTINGS = Path(__file__).resolve().parent.parent / "listings"
# `bbeh_v1`, the rule of version 1, reads "**The answer is:** 7" as a wrong
# answer, so every prompt that asks for that line says how to write it. The
# versions with `short_v1` keep the same prompts.
PLAIN = " Write that line as plain text, without bold or other markup."
PLAIN_ES = " Escribe esa línea como texto sin formato, sin negritas ni otras marcas."


def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


def problem(id, category, skill, difficulty, rubric, prompt, reference, rationale):
    """One fixed question. `rubric` is "exact", "json_fields" or "short_v1"."""
    return id, dict(
        category=category,
        skill=skill,
        difficulty=difficulty,
        rubric=dict(type=rubric),
        variants=[dict(prompt=prompt, reference=reference, rationale=rationale)],
    )


def write(*, name, version, title, summary, language, tags, problems,
          license="CC-BY-4.0", author="Modelshot", source, selection):
    version = str(version)
    ids = [id for id, _ in problems]
    families = [family for _, family in problems]
    assert len(set(ids)) == len(ids), "Repeated problem identifier"
    prompts = [f["variants"][0]["prompt"].strip() for f in families]
    assert len(set(prompts)) == len(prompts), "Repeated prompt"
    pack = dict(name=name, version=version, families=families)
    meta = dict(schema=1, fixed=True, author=author, source=source, license=license,
                selection=selection, seed=None, ids=ids)
    meta["sha256"] = hashlib.sha256(compact([*pack.values(), list(meta.values())])).hexdigest()
    listing = dict(schema=1, title=title, summary=summary, language=language, tags=tags,
                   license=license, pack=dict(**pack, manifest=meta))
    path = LISTINGS / f"{name}@{version}.json"
    path.write_bytes(compact(listing))
    print(f"{path.name}: {len(families)} problems, {path.stat().st_size:,} bytes")
