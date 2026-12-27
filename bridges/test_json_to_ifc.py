import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import ifcopenshell


SCRIPT = Path(__file__).with_name("json_to_ifc.py")


def sample_spec() -> dict:
    return {
        "project_name": "G+3 IFC fixture",
        "plot": {"length_m": 18.0, "width_m": 12.0},
        "setbacks": {"front_m": 0.0, "rear_m": 0.0, "side_m": 0.0},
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
        "boq_summary": None,
    }


class JsonToIfcTests(unittest.TestCase):
    def test_exports_valid_ifc4_structure(self):
        with tempfile.TemporaryDirectory() as directory:
            json_path = Path(directory) / "spec.json"
            ifc_path = Path(directory) / "villa.ifc"
            json_path.write_text(json.dumps(sample_spec()), encoding="utf-8")

            result = subprocess.run(
                [sys.executable, str(SCRIPT), str(json_path), str(ifc_path)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertTrue(ifc_path.is_file())

            model = ifcopenshell.open(ifc_path)
            self.assertEqual(model.schema, "IFC4")
            self.assertEqual(len(model.by_type("IfcBuildingStorey")), 4)
            self.assertGreaterEqual(len(model.by_type("IfcColumn")), 12)
            self.assertGreater(len(model.by_type("IfcBeam")), 0)
            self.assertEqual(len(model.by_type("IfcSlab")), 4)

            columns = model.by_type("IfcColumn")
            first_column = columns[0]
            self.assertEqual(first_column.is_a(), "IfcColumn")
            self.assertEqual(first_column.Name, "C1")

            project = model.by_type("IfcProject")
            self.assertEqual(len(project), 1)
            self.assertEqual(project[0].Name, "G+3 IFC fixture")

    def test_rejects_invalid_json(self):
        with tempfile.TemporaryDirectory() as directory:
            json_path = Path(directory) / "bad.json"
            ifc_path = Path(directory) / "bad.ifc"
            json_path.write_text("{}", encoding="utf-8")

            result = subprocess.run(
                [sys.executable, str(SCRIPT), str(json_path), str(ifc_path)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 1)
            self.assertIn("missing required fields", result.stderr)
            self.assertFalse(ifc_path.exists())


if __name__ == "__main__":
    unittest.main()
