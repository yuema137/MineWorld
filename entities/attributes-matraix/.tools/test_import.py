"""The import tool's own tests (S30-h1 §§5.2, 7; standard-library unittest, offline).

python3 -I -m unittest discover -s entities/attributes-matraix/.tools -p "test_*.py"
"""

from __future__ import annotations

import importlib.util
import json
import re
import shutil
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("matraix_import", HERE / "import.py")
assert _spec is not None and _spec.loader is not None
tool = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tool)


class Planted:
    """A scratch copy of the pack's inputs (`.upstream/`, the root files, the overlay) to plant faults in."""

    def __init__(self) -> None:
        self.directory = tempfile.TemporaryDirectory(prefix="mineworld-import-test-")
        self.pack = Path(self.directory.name) / "pack"
        (self.pack / ".tools").mkdir(parents=True)
        shutil.copytree(tool.PACK / tool.UPSTREAM, self.pack / tool.UPSTREAM)
        for name in ("LICENSE", "CITATION.cff"):
            shutil.copyfile(tool.PACK / name, self.pack / name)
        self.overlay = tool.read_overlay()

    def write_overlay(self) -> None:
        (self.pack / ".tools" / "overlay.yaml").write_text(
            json.dumps(self.overlay), encoding="utf-8"
        )

    def rewrite_schema(self, change) -> None:
        """Changes the schema and pins its new digest, so only the planted fault is refused."""
        path = self.pack / tool.SCHEMA
        document = json.loads(path.read_text(encoding="utf-8"))
        change(document["dimensions"])
        path.write_text(json.dumps(document), encoding="utf-8")
        self.overlay["upstream"]["files"][tool.SCHEMA] = tool.sha256(path)

    def generate(self, graph: Path | None = None) -> dict[str, int]:
        self.write_overlay()
        return tool.generate(self.pack, self.out, graph)

    @property
    def out(self) -> Path:
        return Path(self.directory.name) / "out"

    def graph(self) -> Path:
        """A small stand-in for upstream's graph: every kept dimension a node whose prior weighs its values
        1, 2, 3, … in upstream order (not summing to 1), its digest pinned in the overlay."""
        schema = json.loads((self.pack / tool.SCHEMA).read_text(encoding="utf-8"))
        nodes = [
            {
                "id": dimension["id"],
                "prior": {
                    value: 0.1 * (index + 1)
                    for index, value in enumerate(dimension["values"])
                },
            }
            for dimension in schema["dimensions"]
        ]
        path = Path(self.directory.name) / "graph.json"
        path.write_text(json.dumps({"nodes": nodes}), encoding="utf-8")
        self.overlay["priors"]["graph"]["sha256"] = tool.sha256(path)
        return path

    def close(self) -> None:
        self.directory.cleanup()


class PlantedCase(unittest.TestCase):
    def setUp(self) -> None:
        self.planted = Planted()

    def tearDown(self) -> None:
        self.planted.close()

    def refusal(self) -> str:
        with self.assertRaises(tool.ImportRefused) as raised:
            self.planted.generate()
        return str(raised.exception)


class ImportTest(PlantedCase):
    def test_the_committed_pack_is_the_import_byte_for_byte(self) -> None:
        self.assertEqual(tool.check(tool.PACK), [])

    def test_the_fifty_excluded_dimensions_are_dropped_and_counted(self) -> None:
        dropped = self.planted.generate()
        self.assertEqual(dropped, {"citation-only": 28, "research-use-reference": 22})
        schema = json.loads((tool.PACK / tool.SCHEMA).read_text(encoding="utf-8"))
        excluded = {
            d["id"]
            for d in schema["dimensions"]
            if d.get("source_origin", {}).get("license") not in (None, "MIT")
        }
        self.assertEqual(len(excluded), 50)
        text = "\n".join(
            path.read_text(encoding="utf-8")
            for path in (tool.PACK / "attributes").glob("*.yaml")
        )
        declared = {
            line.strip()[:-1]
            for line in text.splitlines()
            if line.startswith("  ") and not line.startswith("   ")
        }
        self.assertEqual(len(declared), 1240)
        self.assertFalse(excluded & declared)

    def test_one_excluded_dimension_let_through_fails_the_count(self) -> None:
        def let_through(dimensions: list[dict]) -> None:
            for dimension in dimensions:
                if "source_origin" in dimension:
                    del dimension["source_origin"]
                    return

        self.planted.rewrite_schema(let_through)
        self.assertTrue(self.refusal().startswith("ExcludedCount"))

    def test_one_changed_byte_upstream_is_a_provenance_mismatch(self) -> None:
        path = self.planted.pack / tool.SCHEMA
        data = bytearray(path.read_bytes())
        data[100] ^= 1
        path.write_bytes(bytes(data))
        refusal = self.refusal()
        self.assertTrue(refusal.startswith("ProvenanceMismatch"), refusal)
        self.assertIn(tool.SCHEMA, refusal)

    def test_a_value_slug_collision_is_refused(self) -> None:
        def collide(dimensions: list[dict]) -> None:
            dimensions[0]["values"][1] = dimensions[0]["values"][0].upper()

        self.planted.rewrite_schema(collide)
        self.assertTrue(self.refusal().startswith("ValueSlugCollision"))

    def test_an_untransliterated_character_is_refused(self) -> None:
        def accent(dimensions: list[dict]) -> None:
            dimensions[0]["values"][0] = "Naïve"

        self.planted.rewrite_schema(accent)
        self.assertTrue(self.refusal().startswith("UntransliteratedValue"))

    def test_slugs_keep_upstream_words_verbatim(self) -> None:
        table = self.planted.overlay["transliterate"]
        self.assertEqual(tool.slug("Early bird", table, "t"), "early-bird")
        self.assertEqual(tool.slug("Café regular", table, "t"), "cafe-regular")
        self.assertEqual(tool.slug("INTJ — Architect", table, "t"), "intj-architect")
        text = (tool.PACK / "attributes" / "behavior-time.yaml").read_text(
            encoding="utf-8"
        )
        self.assertIn('      early-bird: "Early bird"\n', text)
        self.assertIn('    phrase: "their sleep schedule is {value}"\n', text)

    def test_no_declaration_carries_a_default(self) -> None:
        for path in (tool.PACK / "attributes").glob("*.yaml"):
            self.assertNotIn(
                "\n    default:", path.read_text(encoding="utf-8"), path.name
            )

    def test_generation_is_deterministic(self) -> None:
        self.planted.generate()
        first = tool.generated_files(Path(self.planted.directory.name) / "out")
        shutil.rmtree(Path(self.planted.directory.name) / "out")
        self.planted.generate()
        self.assertEqual(
            first, tool.generated_files(Path(self.planted.directory.name) / "out")
        )


class OverlayTest(PlantedCase):
    """§§5.4–5.7 and Appendices A, B: what the overlay adds, and each refusal by name."""

    def mask(self) -> list[list[str]]:
        return self.planted.overlay["masks"]["candidates"]

    def test_an_excluded_dimension_named_by_the_mask_is_refused(self) -> None:
        schema = json.loads((tool.PACK / tool.SCHEMA).read_text(encoding="utf-8"))
        excluded = next(
            d
            for d in schema["dimensions"]
            if d.get("source_origin", {}).get("license") not in (None, "MIT")
        )
        self.mask()[0] = [excluded["id"], "DM: planted"]
        refusal = self.refusal()
        self.assertTrue(refusal.startswith("ExcludedDimensionNamed"), refusal)
        self.assertIn(excluded["id"], refusal)

    def test_an_unknown_id_named_by_the_mapping_is_refused(self) -> None:
        self.planted.overlay["mapping"]["core.chronotype"]["from"] = "no_such_dimension"
        self.assertTrue(self.refusal().startswith("UnknownDimension"))

    def test_a_mask_over_its_cap_is_refused(self) -> None:
        self.planted.overlay["masks"]["cap"] = 37  # the rule selects 38
        self.assertTrue(self.refusal().startswith("MaskOverCap"))

    def test_a_mask_entry_without_a_reader_line_is_refused(self) -> None:
        self.mask()[0][1] = "warmth to strangers"
        self.assertTrue(self.refusal().startswith("NotAReaderLine"))

    def test_a_mapping_missing_a_source_value_is_refused(self) -> None:
        del self.planted.overlay["mapping"]["core.chronotype"]["values"]["irregular"]
        refusal = self.refusal()
        self.assertTrue(refusal.startswith("MappingUncovered"), refusal)
        self.assertIn("irregular", refusal)

    def test_a_level_order_that_is_not_the_values_is_refused(self) -> None:
        self.planted.overlay["levels"]["lstyle_caffeine"] = ["none", "low", "high"]
        self.assertTrue(self.refusal().startswith("LevelOrderMismatch"))

    def test_the_default_mask_is_derived_from_the_candidates_by_its_rule(self) -> None:
        """F-h1-2 (the operator, 2026-11-28): of the 98 candidates (Appendix A), every mapping source, then
        every other candidate with two or more reader codes; the rest stay in `all`."""
        candidates = self.mask()
        self.assertEqual(len(candidates), 98)
        sources = {view["from"] for view in self.planted.overlay["mapping"].values()}
        expected = [
            identifier
            for identifier, why in candidates
            if identifier in sources or len(why.split(": ", 1)[0].split(", ")) >= 2
        ]
        text = (tool.PACK / "masks" / "matraix-core-100.yaml").read_text(
            encoding="utf-8"
        )
        named = [
            line.split("attributes-matraix.", 1)[1].split(",", 1)[0]
            for line in text.splitlines()
            if line.startswith("  - { id: attributes-matraix.")
        ]
        self.assertEqual(named, expected)
        self.assertEqual(len(named), 38)

    def test_the_candidates_and_their_reader_codes_are_the_reviewed_appendix_a(
        self,
    ) -> None:
        """Red team F4: the rule counts reader codes, so a code invented in the overlay would move a dimension
        into the mask and the regenerated pack would still agree with the rule. The candidates' ids, order and
        codes are therefore pinned to the frozen design's Appendix A, the reviewed table; changing one is a
        design change, reviewed there."""
        design = (
            HERE.parents[2] / ".structured-coding/plans/mvp0/pr-s30h-matraix-backend.md"
        )
        text = design.read_text(encoding="utf-8")
        table = text.split("## Appendix A", 1)[1].split("\n## ", 1)[0]
        reviewed = []
        for line in table.splitlines():
            cells = [cell.strip() for cell in line.split("|")]
            if len(cells) == 5 and cells[1].isdigit():
                codes = re.split(r"[:→(]", cells[3], maxsplit=1)[0].strip()
                reviewed.append((cells[2].strip("`"), codes))
        overlay = [
            (identifier, why.split(": ", 1)[0].split(" (", 1)[0].strip())
            for identifier, why in self.mask()
        ]
        self.assertEqual(len(reviewed), 98)
        self.assertEqual(overlay, reviewed)

    def test_promoting_a_candidate_to_two_readers_adds_it_to_the_mask(self) -> None:
        candidates = self.mask()
        row = next(row for row in candidates if row[0] == "gender_identity")
        row[1] = "ME, DM: planted"
        self.planted.generate()
        text = (self.planted.out / "masks" / "matraix-core-100.yaml").read_text(
            encoding="utf-8"
        )
        self.assertIn("attributes-matraix.gender_identity,", text)
        self.assertEqual(text.count("  - { id: "), 39)

    def test_the_default_mask_names_38_kept_dimensions_with_reader_lines(self) -> None:
        text = (tool.PACK / "masks" / "matraix-core-100.yaml").read_text(
            encoding="utf-8"
        )
        entries = [
            line
            for line in text.splitlines()
            if line.startswith("  - { id: attributes-matraix.")
        ]
        self.assertEqual(len(entries), 38)
        backend = (tool.PACK / "backends" / "matraix.yaml").read_text(encoding="utf-8")
        self.assertIn(
            "masks: { default: matraix-core-100, ships: [matraix-core-100] }\n", backend
        )
        self.assertIn(
            "keeps: [core.natal-sex, core.ancestry, core.age-band]\n", backend
        )
        self.assertIn("mapping: matraix\n", backend)

    def test_private_dimensions_carry_no_reader_facet_and_no_rank(self) -> None:
        private = 0
        for path in (tool.PACK / "attributes").glob("*.yaml"):
            for block in re.split(r"\n  (?=[a-z])", path.read_text(encoding="utf-8"))[
                1:
            ]:
                if "\n    visibility: private\n" in block:
                    private += 1
                    facets = block.split("facets: [", 1)[1].split("]", 1)[0].split(", ")
                    self.assertEqual(len(facets), 1, block.splitlines()[0])
                    self.assertTrue(facets[0].startswith("category."))
                    self.assertNotIn("prompt_rank", block)
        self.assertEqual(private, 15 + 25)

    def test_a_masked_dimension_carries_its_readers_and_a_level_order(self) -> None:
        text = (tool.PACK / "attributes" / "interests-culture.yaml").read_text(
            encoding="utf-8"
        )
        block = text.split("\n  lstyle_smoking:\n", 1)[1].split("\n  lstyle_", 1)[0]
        self.assertIn("facets: [category.interests-culture, observed, prompt]", block)
        self.assertIn("prompt_rank: 100", block)
        self.assertIn("kind: { level: [never, former, occasional, regular] }", block)
        self.assertIn("visibility: perceivable", block)

    def test_the_mapping_reads_the_source_in_order(self) -> None:
        text = (tool.PACK / "mappings" / "matraix.yaml").read_text(encoding="utf-8")
        self.assertIn(
            "  core.chronotype:\n    from: lstyle_sleep_schedule\n    values: { early-bird: early-bird, "
            "night-owl: night-owl, irregular: neutral, flexible: neutral, shift-based: neutral }\n",
            text,
        )
        self.assertEqual(text.count("\n    from: "), 27)

    def test_priors_from_the_graph_sum_to_one_in_millionths(self) -> None:
        graph = self.planted.graph()
        self.planted.generate(graph)
        counts = {}
        for relative in tool.priors_files(self.planted.overlay):
            text = (self.planted.out / relative).read_text(encoding="utf-8")
            rows = [
                line for line in text.splitlines() if line.startswith("    prior: ")
            ]
            counts[relative] = len(rows)
            for row in rows:
                cells = row.split("{ ", 1)[1].rsplit(" }", 1)[0].split(", ")
                total = sum(
                    round(float(cell.rsplit(": ", 1)[1]) * tool.MILLION)
                    for cell in cells
                )
                self.assertEqual(total, tool.MILLION, row)
            self.assertNotIn("age_bracket", text)
        # every kept dimension but the derived age_bracket; the default mask's 38
        self.assertEqual(
            counts,
            {
                "populations/matraix-core-100-priors.yaml": 38,
                "populations/matraix-world-priors.yaml": 1240 - 1,
            },
        )

    def test_largest_remainder_breaks_ties_to_the_lower_index(self) -> None:
        from fractions import Fraction

        self.assertEqual(tool.micro_shares([Fraction(1)] * 3), [333334, 333333, 333333])
        self.assertEqual(tool.decimal_text(205000), "0.205")
        self.assertEqual(tool.decimal_text(0), "0")
        self.assertEqual(tool.decimal_text(tool.MILLION), "1")

    def test_a_graph_other_than_the_pinned_one_is_a_provenance_mismatch(self) -> None:
        graph = self.planted.graph()
        self.planted.overlay["priors"]["graph"]["sha256"] = "0" * 64
        with self.assertRaises(tool.ImportRefused) as raised:
            self.planted.generate(graph)
        self.assertTrue(str(raised.exception).startswith("ProvenanceMismatch"))

    def test_without_the_graph_the_priors_are_checked_by_digest(self) -> None:
        self.assertEqual(tool.check(tool.PACK), [])
        self.planted.overlay["priors"]["sha256"][
            "populations/matraix-world-priors.yaml"
        ] = "0" * 64
        self.planted.write_overlay()
        for directory in (*tool.GENERATED, tool.PRIORS):
            shutil.copytree(tool.PACK / directory, self.planted.pack / directory)
        differences = tool.check(self.planted.pack)
        self.assertEqual(len(differences), 1, differences)
        self.assertIn("is not the overlay's", differences[0])


if __name__ == "__main__":
    unittest.main()
