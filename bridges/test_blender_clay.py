import json
import tempfile
import unittest
from pathlib import Path

from blender_clay import PreviewError, build_geometry, load_spec


def sample_spec() -> dict:
    return {
        "project_name": "G+3 clay preview fixture",
        "plot": {"length_m": 18.0, "width_m": 12.0},
        "setbacks": {"front_m": 1.0, "rear_m": 2.0, "side_m": 1.0},
        "grid_axes": {
            "x_m": [0.0, 3.0, 6.0, 9.0],
            "y_m": [0.0, 4.0, 8.0, 13.0],
        },
        "columns": [
            {
                "id": f"C{index + 1}",
                "x_m": x,
                "y_m": y,
                "width_m": 0.3,
                "depth_m": 0.45,
                "rotation_deg": 0.0,
            }
            for index, (x, y) in enumerate(
                [(x, y) for y in [0.0, 4.0, 8.0] for x in [0.0, 3.0, 6.0, 9.0]]
            )
        ],
        "storeys": [
            {"name": "GF", "elevation_m": 0.0, "height_m": 3.2},
            {"name": "1F", "elevation_m": 3.2, "height_m": 3.3},
            {"name": "2F", "elevation_m": 6.5, "height_m": 3.3},
            {"name": "3F", "elevation_m": 9.8, "height_m": 3.3},
        ],
        "material": {
            "concrete_grade": "M25",
            "reinforcement_grade": "Fe500D",
        },
    }


class BlenderClayTests(unittest.TestCase):
    def test_builds_g3_columns_beams_and_setback_markers(self):
        boxes = build_geometry(sample_spec())

        columns = [box for box in boxes if box.name.startswith("C")]
        beams = [box for box in boxes if box.name.startswith("Beam")]
        setbacks = [box for box in boxes if box.material == "setback"]

        self.assertEqual(len(columns), 12 * 4)
        self.assertEqual(len(beams), 32)
        self.assertEqual(len(setbacks), 4)
        self.assertTrue(all(box.material == "structure" for box in columns + beams))
        self.assertEqual(columns[0].dimensions, (0.3, 0.45, 3.2))

    def test_retains_column_rotation_in_scene_geometry(self):
        spec = sample_spec()
        spec["columns"][0]["rotation_deg"] = 90.0

        first_column = next(
            box for box in build_geometry(spec) if box.name == "C1_GF"
        )

        self.assertAlmostEqual(first_column.rotation_z, 1.5707963267948966)

    def test_keeps_beams_within_short_storey_height(self):
        spec = sample_spec()
        spec["storeys"] = [{"name": "GF", "elevation_m": 0.0, "height_m": 0.2}]

        beam = next(box for box in build_geometry(spec) if box.name.startswith("BeamX"))

        self.assertEqual(beam.dimensions[2], 0.2)
        self.assertEqual(beam.location[2], 0.1)

    def test_rejects_invalid_buildable_area(self):
        spec = sample_spec()
        spec["setbacks"]["side_m"] = 6.0

        with self.assertRaisesRegex(PreviewError, "no positive buildable area"):
            build_geometry(spec)

    def test_rejects_missing_material_grade(self):
        spec = sample_spec()
        spec["material"]["concrete_grade"] = ""

        with self.assertRaisesRegex(PreviewError, "material.concrete_grade"):
            build_geometry(spec)

    def test_loads_and_validates_project_spec_json(self):
        spec = sample_spec()
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "spec.json"
            path.write_text(json.dumps(spec), encoding="utf-8")

            self.assertEqual(load_spec(path), spec)

    def test_reports_malformed_project_spec_json(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bad.json"
            path.write_text("{", encoding="utf-8")

            with self.assertRaisesRegex(PreviewError, "invalid ProjectSpec JSON"):
                load_spec(path)


if __name__ == "__main__":
    unittest.main()
