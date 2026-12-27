#!/usr/bin/env python3

import argparse
import json
import math
import sys
from pathlib import Path
from typing import Any


class EtabsExportError(RuntimeError):
    pass


def _api_outputs(result: Any, operation: str) -> tuple[Any, ...]:
    if not isinstance(result, (tuple, list)) or not result:
        raise EtabsExportError(f"{operation} returned an invalid ETABS API result")
    if not isinstance(result[-1], int):
        raise EtabsExportError(f"{operation} did not return an ETABS status code")
    if result[-1] != 0:
        raise EtabsExportError(
            f"{operation} failed with ETABS return code {result[-1]}"
        )
    return tuple(result[:-1])


def _api_status(result: Any, operation: str) -> None:
    if not isinstance(result, int):
        raise EtabsExportError(f"{operation} did not return an ETABS status code")
    if result != 0:
        raise EtabsExportError(
            f"{operation} failed with ETABS return code {result}"
        )


def _finite(value: Any, field: str) -> float:
    try:
        result = float(value)
    except (TypeError, ValueError) as error:
        raise EtabsExportError(f"{field} is not numeric") from error
    if not math.isfinite(result):
        raise EtabsExportError(f"{field} is not finite")
    return result


def _records_from_arrays(
    count: int,
    arrays: tuple[Any, ...],
    fields: tuple[str, ...],
    operation: str,
) -> list[dict[str, Any]]:
    if count < 0 or len(arrays) != len(fields):
        raise EtabsExportError(f"{operation} returned an invalid result count")
    for field, values in zip(fields, arrays):
        if values is None or len(values) < count:
            raise EtabsExportError(
                f"{operation} returned fewer {field} values than expected"
            )
    return [
        {
            field: values[index]
            for field, values in zip(fields, arrays)
        }
        for index in range(count)
    ]


def collect_etabs_results(
    sap_model: Any, load_cases: list[str], ground_story: str = "GF"
) -> dict[str, Any]:
    if not load_cases or any(not case.strip() for case in load_cases):
        raise EtabsExportError("at least one non-empty load case is required")
    if not ground_story.strip():
        raise EtabsExportError("ground story must not be empty")

    _api_status(sap_model.SetPresentUnits(6), "SetPresentUnits(kN_m_C)")
    _api_status(
        sap_model.Results.Setup.DeselectAllCasesAndCombosForOutput(),
        "DeselectAllCasesAndCombosForOutput",
    )
    for load_case in load_cases:
        _api_status(
            sap_model.Results.Setup.SetCaseSelectedForOutput(load_case),
            f"SetCaseSelectedForOutput({load_case})",
        )

    base_result = _api_outputs(sap_model.Results.BaseReact(), "BaseReact")
    if len(base_result) != 13:
        raise EtabsExportError("BaseReact returned an unexpected output shape")
    number_results = int(base_result[0])
    base_records = _records_from_arrays(
        number_results,
        (
            base_result[1],
            base_result[2],
            base_result[3],
            base_result[4],
            base_result[5],
        ),
        ("load_case", "step_type", "step_number", "fx_kn", "fy_kn"),
        "BaseReact",
    )
    base_reactions = [
        {
            "load_case": str(record["load_case"]),
            "step_type": str(record["step_type"]),
            "step_number": _finite(record["step_number"], "BaseReact.step_number"),
            "vx_kn": _finite(record["fx_kn"], "BaseReact.FX"),
            "vy_kn": _finite(record["fy_kn"], "BaseReact.FY"),
        }
        for record in base_records
    ]
    if not base_reactions:
        raise EtabsExportError(
            "BaseReact returned no results for the selected load cases"
        )

    frame_names_result = _api_outputs(
        sap_model.FrameObj.GetNameList(), "FrameObj.GetNameList"
    )
    if len(frame_names_result) != 2:
        raise EtabsExportError("FrameObj.GetNameList returned an unexpected output shape")
    frame_count = int(frame_names_result[0])
    frame_names = frame_names_result[1]
    if frame_names is None or len(frame_names) < frame_count:
        raise EtabsExportError("FrameObj.GetNameList returned an incomplete name list")

    governing_columns: dict[str, dict[str, Any]] = {}
    for frame_name in frame_names[:frame_count]:
        orientation_result = _api_outputs(
            sap_model.FrameObj.GetDesignOrientation(frame_name),
            f"FrameObj.GetDesignOrientation({frame_name})",
        )
        if len(orientation_result) != 1:
            raise EtabsExportError(
                f"FrameObj.GetDesignOrientation({frame_name}) returned an unexpected output shape"
            )
        if int(orientation_result[0]) != 1:
            continue

        label_result = _api_outputs(
            sap_model.FrameObj.GetLabelFromName(frame_name),
            f"FrameObj.GetLabelFromName({frame_name})",
        )
        if len(label_result) != 2:
            raise EtabsExportError(
                f"FrameObj.GetLabelFromName({frame_name}) returned an unexpected output shape"
            )
        label, story = label_result
        if str(story).casefold() != ground_story.casefold():
            continue

        force_result = _api_outputs(
            sap_model.Results.FrameForce(frame_name, 0),
            f"Results.FrameForce({frame_name})",
        )
        if len(force_result) != 14:
            raise EtabsExportError(
                f"Results.FrameForce({frame_name}) returned an unexpected output shape"
            )
        force_count = int(force_result[0])
        force_records = _records_from_arrays(
            force_count,
            (
                force_result[1],
                force_result[2],
                force_result[3],
                force_result[4],
                force_result[5],
                force_result[6],
                force_result[7],
                force_result[8],
            ),
            (
                "object",
                "object_station",
                "element",
                "element_station",
                "load_case",
                "step_type",
                "step_number",
                "p_kn",
            ),
            f"Results.FrameForce({frame_name})",
        )
        for record in force_records:
            p_kn = _finite(record["p_kn"], "FrameForce.P")
            candidate = {
                "name": str(frame_name),
                "label": str(label),
                "story": str(story),
                "load_case": str(record["load_case"]),
                "step_type": str(record["step_type"]),
                "step_number": _finite(
                    record["step_number"], "FrameForce.step_number"
                ),
                "p_kn": p_kn,
            }
            current = governing_columns.get(str(frame_name))
            if current is None or abs(p_kn) > abs(current["p_kn"]):
                governing_columns[str(frame_name)] = candidate

    if not governing_columns:
        raise EtabsExportError(
            f"no ground-floor columns found for story '{ground_story}'"
        )

    return {
        "schema_version": 1,
        "source": "ETABS OAPI",
        "units": {"force": "kN", "length": "m"},
        "load_cases": list(load_cases),
        "ground_story": ground_story,
        "base_reactions": base_reactions,
        "column_axial_loads": [
            governing_columns[name] for name in sorted(governing_columns)
        ],
    }


def attach_to_running_etabs() -> tuple[Any, Any]:
    try:
        import comtypes.client
        import comtypes.gen.ETABSv1
    except ImportError as error:
        raise EtabsExportError(
            "ETABS extraction requires Windows with comtypes and the ETABS API installed"
        ) from error

    try:
        helper = comtypes.client.CreateObject("ETABSv1.Helper")
        helper = helper.QueryInterface(comtypes.gen.ETABSv1.cHelper)
        etabs_object = helper.GetObject("CSI.ETABS.API.ETABSObject")
    except (OSError, AttributeError) as error:
        raise EtabsExportError(
            "could not attach to the active ETABS instance; start ETABS and open an analyzed model"
        ) from error
    return etabs_object, etabs_object.SapModel


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Export selected ETABS base reactions and ground-story column forces."
    )
    parser.add_argument(
        "--case",
        action="append",
        required=True,
        dest="load_cases",
        help="ETABS load case to include; repeat for multiple cases",
    )
    parser.add_argument(
        "--ground-story",
        default="GF",
        help="ETABS story name whose columns are exported (default: GF)",
    )
    parser.add_argument(
        "--out",
        default="etabs_results.json",
        help="JSON output path (default: etabs_results.json)",
    )
    args = parser.parse_args()

    try:
        _etabs_object, sap_model = attach_to_running_etabs()
        results = collect_etabs_results(
            sap_model, args.load_cases, args.ground_story
        )
        output = Path(args.out)
        output.write_text(
            json.dumps(results, indent=2, allow_nan=False) + "\n",
            encoding="utf-8",
        )
    except (EtabsExportError, OSError, TypeError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1

    print(output)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
