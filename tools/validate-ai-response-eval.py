#!/usr/bin/env python3
"""Validate Task 016D's development corpus against canonical local catalogs."""

import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CORPUS_PATH = ROOT / "benchmarks" / "ai-response-evaluation-dev-v1.json"
HELDOUT_PATH = ROOT / "benchmarks" / "ai-generalization-heldout-v1.json"
EXPECTED_HELDOUT_SHA256 = "2EFE43F688157D7AEC8CD539A4A037070BB5E79B9F6B0B480BBAED5082CE2337"
LOCALES = ("en", "ru", "uk")
CONTEXTS = {
    "general", "relationships", "career", "education", "finances",
    "personalDevelopment", "decisions", "goalsCompetition",
}
POSITIONS = ("current-situation", "main-obstacle", "practical-guidance")

def read(path: Path):
    return json.loads(path.read_text(encoding="utf-8-sig"))

def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)

def validate_v2_response(response: dict, schema: dict, result_id: str) -> None:
    properties = schema["properties"]
    require(isinstance(response, dict), f"non-object V2 response in {result_id}")
    require(set(response) == set(schema["required"]), f"V2 top-level fields mismatch in {result_id}")
    require(response["schemaVersion"] == properties["schemaVersion"]["const"], f"wrong V2 schema version in {result_id}")
    answer = response["answer"]
    require(isinstance(answer, str) and properties["answer"]["minLength"] <= len(answer) <= properties["answer"]["maxLength"], f"V2 answer length/type invalid in {result_id}")
    references = response["references"]
    require(isinstance(references, list) and len(references) <= schema["properties"]["references"]["maxItems"], f"V2 references invalid in {result_id}")
    item_schema = schema["properties"]["references"]["items"]
    for reference in references:
        require(isinstance(reference, dict) and set(reference) == set(item_schema["required"]), f"V2 reference fields invalid in {result_id}")
        position_id = reference["positionId"]
        card_id = reference["cardId"]
        require(isinstance(position_id, str) and 1 <= len(position_id) <= 80, f"V2 position ID invalid in {result_id}")
        require(isinstance(card_id, str) and len(card_id) <= 80 and re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", card_id), f"V2 card ID invalid in {result_id}")

def main() -> None:
    corpus = read(CORPUS_PATH)
    schema = read(ROOT / "content/schemas/ai-interpretation-response-v2.schema.json")
    knowledge = read(ROOT / "content/knowledge/rider_waite_smith.json")
    spread_catalog = read(ROOT / "content/spreads.json")
    source_catalog = read(ROOT / "content/sources/tarot-reference-sources.json")
    cards = {record["cardId"]: record for record in knowledge["records"]}
    sources = {source["id"] for source in source_catalog["sources"]}
    spread = next(item for item in spread_catalog["spreads"] if item["id"] == "situation-obstacle-advice")
    positions = {position["id"]: position for position in spread["positions"]}
    fixtures = corpus["fixtures"]

    require(corpus["developmentOnly"] is True, "developmentOnly must be true")
    require(corpus["caseCount"] == 144 == len(fixtures), "expected 144 complete cases")
    counts = {locale: sum(item["locale"] == locale for item in fixtures) for locale in LOCALES}
    require(counts == {"en": 48, "ru": 48, "uk": 48}, f"unexpected locale distribution: {counts}")
    ids = [item["id"] for item in fixtures]
    require(len(ids) == len(set(ids)), "duplicate fixture IDs")
    require(sum(item["scenarioId"] == "online-ranking-dota" for item in fixtures) == 1, "Dota must occur exactly once")
    heldout_digest = hashlib.sha256(HELDOUT_PATH.read_bytes()).hexdigest().upper()
    require(heldout_digest == EXPECTED_HELDOUT_SHA256, f"held-out checksum changed: {heldout_digest}")
    heldout = read(HELDOUT_PATH)
    heldout_text = json.dumps(heldout, ensure_ascii=False)
    total_evidence = 0

    for fixture in fixtures:
        locale = fixture["locale"]
        require(locale in LOCALES, f"unsupported locale in {fixture['id']}")
        require(fixture["question"].strip(), f"empty question in {fixture['id']}")
        require(fixture["question"] not in heldout_text, f"held-out question reused in development: {fixture['id']}")
        require(fixture["contextHints"] and set(fixture["contextHints"]).issubset(CONTEXTS), f"invalid contexts in {fixture['id']}")
        require(all(value.strip() for value in fixture["localizedContextHints"]), f"missing localized context label in {fixture['id']}")
        require(all(value.strip() for value in fixture["expectedInterpretationCriteria"]), f"missing criteria in {fixture['id']}")
        if locale in {"ru", "uk"}:
            require(any("\u0400" <= char <= "\u052f" for char in fixture["question"]), f"question is not Cyrillic in {fixture['id']}")
            require(any("\u0400" <= char <= "\u052f" for char in fixture["expectedInterpretationCriteria"][0]), f"criteria is not Cyrillic in {fixture['id']}")
        if fixture["topic"] == "conversation_follow_up":
            require(fixture["followUpContext"], f"follow-up missing in {fixture['id']}")
        evidence = fixture["cardEvidence"]
        require(len(evidence) == 3, f"expected three cards in {fixture['id']}")
        require(len({card["cardId"] for card in evidence}) == 3, f"duplicate drawn card in {fixture['id']}")
        require(tuple(card["positionId"] for card in evidence) == POSITIONS, f"spread position mismatch in {fixture['id']}")
        require(len(fixture["positionMetadata"]) == 3, f"position metadata incomplete in {fixture['id']}")
        for card, position_data in zip(evidence, fixture["positionMetadata"]):
            record = cards.get(card["cardId"])
            require(record is not None, f"unknown card ID in {fixture['id']}: {card['cardId']}")
            orientation = card["orientation"]
            context = card["contextId"]
            require(orientation in {"upright", "reversed"}, f"invalid orientation in {fixture['id']}")
            require(context in CONTEXTS, f"invalid card context in {fixture['id']}")
            require(card["meaning"] == record[orientation]["detailedMeaning"][locale], f"meaning not from canonical locale in {fixture['id']}")
            require(card["contextualMeaning"] == record["contexts"][context][orientation][locale], f"context evidence mismatch in {fixture['id']}")
            require(card["questionLink"] == record["contexts"][context]["reflection"][locale], f"localized reflection mismatch in {fixture['id']}")
            require(card["knowledgeRecordId"] == record["recordId"] and card["knowledgeRecordVersion"] == record["recordVersion"], f"knowledge provenance mismatch in {fixture['id']}")
            require(card["sourceRefs"] and set(card["sourceRefs"]).issubset(sources), f"invalid source reference in {fixture['id']}")
            source_position = positions[card["positionId"]]
            require(position_data["positionId"] == card["positionId"], f"position metadata key mismatch in {fixture['id']}")
            for key in ("name", "description", "semanticMeaning", "interpretationGuidance"):
                require(position_data[key] == source_position[key][locale] and position_data[key].strip(), f"localized spread {key} mismatch in {fixture['id']}")
            total_evidence += 1

        prompt = fixture["v2PromptInput"]
        require(prompt["schemaVersion"] == 2 and prompt["locale"] == locale, f"V2 prompt metadata mismatch in {fixture['id']}")
        require(prompt["question"]["originalQuestion"] == fixture["question"], f"V2 question mismatch in {fixture['id']}")
        require(prompt["question"]["followUpContext"] == fixture["followUpContext"], f"V2 follow-up mismatch in {fixture['id']}")
        require([entry["cardId"] for entry in prompt["positions"]] == [entry["cardId"] for entry in evidence], f"V2 card evidence mismatch in {fixture['id']}")
        require(not any(criteria in json.dumps(prompt, ensure_ascii=False) for criteria in fixture["expectedInterpretationCriteria"]), f"rubric leakage into model input in {fixture['id']}")

    def validate_result_directory(directory: Path) -> list[dict]:
        results = []
        for path in sorted(directory.glob("*.json")):
            if path.name == "diagnostics-summary.json":
                continue
            result = read(path)
            response = result.get("aiResponse")
            require(response is not None, f"missing AI response in {path.name}")
            validate_v2_response(response, schema, path.stem)
            snapshot = result["readingSnapshot"]
            require(snapshot["readingId"] == result["classicOutput"]["readingId"], f"Classic snapshot mismatch in {path.name}")
            by_position = {drawn["positionId"]: drawn["cardId"] for drawn in snapshot["drawnCards"]}
            seen = set()
            for reference in response["references"]:
                require(reference["positionId"] in by_position, f"unknown response position in {path.name}")
                require(by_position[reference["positionId"]] == reference["cardId"], f"wrong card-position pair in {path.name}")
                require(reference["positionId"] not in seen, f"duplicate response reference in {path.name}")
                seen.add(reference["positionId"])
            results.append(result)
        return results

    dev_results = validate_result_directory(ROOT / "benchmarks/task016d-ai-results")
    heldout_results = validate_result_directory(ROOT / "benchmarks/task016d-heldout-results")
    heldout_ids = {case["id"]: case["locale"] for case in heldout["cases"]}
    require(len(heldout_results) == 18, f"expected 18 final held-out result pairs, got {len(heldout_results)}")
    for result in heldout_results:
        require(result["fixtureId"] in heldout_ids, f"unexpected held-out result ID: {result['fixtureId']}")
        require(result["locale"] == heldout_ids[result["fixtureId"]], f"held-out locale mismatch: {result['fixtureId']}")

    print(f"PASS: {len(fixtures)} fixtures; EN/RU/UK={counts}; {total_evidence} canonical localized card evidence entries.")
    print(f"PASS: 1 Dota case; 48 native-language follow-up/context-ready scenarios per locale.")
    print(f"PASS: canonical spread positions, provenance, IDs and localized evidence verified.")
    print(f"PASS: held-out SHA-256 unchanged: {heldout_digest}")
    print(f"PASS: {len(dev_results)} dev and {len(heldout_results)} one-shot held-out responses conform to V2 schema and snapshot reference rules.")

if __name__ == "__main__":
    main()
