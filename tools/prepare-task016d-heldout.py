#!/usr/bin/env python3
"""Prepare one-shot held-out pairs without changing or copying into dev corpus."""

import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HELDOUT = ROOT / "benchmarks" / "ai-generalization-heldout-v1.json"
EXPECTED_SHA = "2EFE43F688157D7AEC8CD539A4A037070BB5E79B9F6B0B480BBAED5082CE2337"

def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    source_bytes = HELDOUT.read_bytes()
    digest = hashlib.sha256(source_bytes).hexdigest().upper()
    if digest != EXPECTED_SHA:
        raise SystemExit(f"Protected held-out checksum mismatch; stopped: {digest}")

    heldout = json.loads(source_bytes)
    knowledge = json.loads((ROOT / "content/knowledge/rider_waite_smith.json").read_text(encoding="utf-8"))
    spreads = json.loads((ROOT / "content/spreads.json").read_text(encoding="utf-8"))
    cards = {record["cardId"]: record for record in knowledge["records"]}
    spread = next(item for item in spreads["spreads"] if item["id"] == "situation-obstacle-advice")
    positions = {item["id"]: item for item in spread["positions"]}
    # One fixed, question-independent draw is shared across held-out cases so
    # coverage varies only by the held-out question and its declared locale.
    card_positions = [
        ("major-09-the-hermit", "current-situation", "upright"),
        ("minor-swords-two", "main-obstacle", "reversed"),
        ("major-17-the-star", "practical-guidance", "upright"),
    ]
    fixtures = []
    for case in heldout["cases"]:
        locale = case["locale"]
        evidence = []
        position_metadata = []
        for card_id, position_id, orientation in card_positions:
            record = cards[card_id]
            context = record["contexts"]["general"]
            pos = positions[position_id]
            evidence.append({
                "cardId": card_id,
                "positionId": position_id,
                "orientation": orientation,
                "contextId": "general",
                "meaning": record[orientation]["detailedMeaning"][locale],
                "contextualMeaning": context[orientation][locale],
                "questionLink": context["reflection"][locale],
                "knowledgeRecordId": record["recordId"],
                "knowledgeRecordVersion": record["recordVersion"],
                "sourceRefs": record["sources"],
            })
            position_metadata.append({
                "positionId": position_id,
                "name": pos["name"][locale],
                "description": pos["description"][locale],
                "semanticMeaning": pos["semanticMeaning"][locale],
                "interpretationGuidance": pos["interpretationGuidance"][locale],
            })
        follow_up = case.get("followUpContext")
        question = case["question"]
        fixtures.append({
            "id": case["id"],
            "scenarioId": case["id"],
            "topic": "held_out_generalization",
            "locale": locale,
            "question": question,
            "followUpContext": follow_up,
            "contextHints": ["general"],
            "localizedContextHints": {"en": "general reflection", "ru": "общие размышления", "uk": "загальні роздуми"}[locale],
            "positionMetadata": position_metadata,
            "cardEvidence": evidence,
            "v2PromptInput": {
                "schemaVersion": 2,
                "readingId": case["id"],
                "locale": locale,
                "intentHints": ["open_reflection"],
                "contextHints": ["general"],
                "question": {"originalQuestion": question, "followUpContext": follow_up},
                "userKnownFacts": [],
                "unknownUserFacts": [{"topic": {"en": "other personal circumstances", "ru": "прочие личные обстоятельства", "uk": "інші особисті обставини"}[locale]}],
                "positions": [{key: item[key] for key in ("cardId", "positionId", "orientation", "meaning", "contextualMeaning", "questionLink")} for item in evidence],
            },
            # These original held-out coverage tags remain evaluator metadata and
            # are never placed in the model input or development corpus.
            "expectedInterpretationCriteria": case["coverage"],
        })

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps({"fixtures": fixtures}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    after = hashlib.sha256(HELDOUT.read_bytes()).hexdigest().upper()
    if after != EXPECTED_SHA:
        raise SystemExit(f"Protected held-out checksum changed during preparation: {after}")
    print(f"Prepared {len(fixtures)} one-shot held-out cases in {args.output}; source SHA-256 unchanged: {after}")

if __name__ == "__main__":
    main()
