import unittest

from etabs_pull import EtabsExportError, collect_etabs_results


class FakeSetup:
    def __init__(self):
        self.selected_cases = []

    def DeselectAllCasesAndCombosForOutput(self):
        self.selected_cases.clear()
        return 0

    def SetCaseSelectedForOutput(self, load_case):
        self.selected_cases.append(load_case)
        return 0


class FakeResults:
    def __init__(self):
        self.Setup = FakeSetup()

    def BaseReact(self):
        return (
            2,
            ["EQX", "EQY"],
            ["Max", "Max"],
            [0.0, 0.0],
            [120.0, 0.0],
            [0.0, -95.0],
            [1000.0, 1000.0],
            [0.0, 0.0],
            [0.0, 0.0],
            [0.0, 0.0],
            0.0,
            0.0,
            0.0,
            0,
        )

    def FrameForce(self, name, item_type):
        if item_type != 0:
            raise AssertionError("frame forces should request ObjectElm results")
        return (
            2,
            [name, name],
            [0.0, 3.2],
            [name, name],
            [0.0, 3.2],
            ["EQX", "EQY"],
            ["Max", "Max"],
            [0.0, 0.0],
            [-250.0, 310.0],
            [0.0, 0.0],
            [0.0, 0.0],
            [0.0, 0.0],
            [0.0, 0.0],
            [0.0, 0.0],
            0,
        )


class FakeFrameObjects:
    def GetNameList(self):
        return 2, ["C1", "B1"], 0

    def GetDesignOrientation(self, name):
        return (1 if name == "C1" else 2), 0

    def GetLabelFromName(self, name):
        return name, "GF", 0


class FakeSapModel:
    def __init__(self):
        self.Results = FakeResults()
        self.FrameObj = FakeFrameObjects()
        self.units = None

    def SetPresentUnits(self, units):
        self.units = units
        return 0


class EtabsPullTests(unittest.TestCase):
    def test_collects_selected_reactions_and_governing_ground_column_force(self):
        sap_model = FakeSapModel()
        result = collect_etabs_results(sap_model, ["EQX", "EQY"], "GF")

        self.assertEqual(sap_model.units, 6)
        self.assertEqual(sap_model.Results.Setup.selected_cases, ["EQX", "EQY"])
        self.assertEqual(result["units"]["force"], "kN")
        self.assertEqual(len(result["base_reactions"]), 2)
        self.assertEqual(len(result["column_axial_loads"]), 1)
        self.assertEqual(result["column_axial_loads"][0]["name"], "C1")
        self.assertEqual(result["column_axial_loads"][0]["p_kn"], 310.0)
        self.assertEqual(result["column_axial_loads"][0]["load_case"], "EQY")

    def test_reports_failed_etabs_calls(self):
        sap_model = FakeSapModel()
        sap_model.SetPresentUnits = lambda units: 4

        with self.assertRaisesRegex(EtabsExportError, "SetPresentUnits"):
            collect_etabs_results(sap_model, ["EQX"])

    def test_requires_selected_load_case(self):
        with self.assertRaisesRegex(EtabsExportError, "at least one"):
            collect_etabs_results(FakeSapModel(), [])


if __name__ == "__main__":
    unittest.main()
