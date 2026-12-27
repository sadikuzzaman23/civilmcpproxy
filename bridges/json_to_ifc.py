#!/usr/bin/env python3

import argparse
import json
import math
import sys
from pathlib import Path
from typing import Any

import ifcopenshell
from ifcopenshell.api.aggregate import assign_object
from ifcopenshell.api.context import add_context
from ifcopenshell.api.root import create_entity
from ifcopenshell.api.unit import assign_unit


class SpecError(ValueError):
    pass


def _finite_number(value: Any, name: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise SpecError(f"{name} must be a number")
    result = float(value)
    if not math.isfinite(result):
        raise SpecError(f"{name} must be finite")
    return result


def _positive_number(value: Any, name: str) -> float:
    result = _finite_number(value, name)
    if result <= 0:
        raise SpecError(f"{name} must be greater than zero")
    return result


def validate_spec(spec: dict[str, Any]) -> dict[str, Any]:
    required = {
        "project_name",
        "plot",
        "setbacks",
        "grid_axes",
        "columns",
        "storeys",
        "material",
    }
    missing = sorted(required.difference(spec))
    if missing:
        raise SpecError(f"missing required fields: {', '.join(missing)}")

    for name in ("project_name",):
        if not isinstance(spec[name], str) or not spec[name].strip():
            raise SpecError(f"{name} must be a non-empty string")

    plot = spec["plot"]
    for name in ("length_m", "width_m"):
        _positive_number(plot.get(name), f"plot.{name}")

    if not isinstance(spec["grid_axes"], dict):
        raise SpecError("grid_axes must be an object")
    for axis in ("x_m", "y_m"):
        values = spec["grid_axes"].get(axis)
        if not isinstance(values, list) or not values:
            raise SpecError(f"grid_axes.{axis} must be a non-empty array")
        for value in values:
            _finite_number(value, f"grid_axes.{axis}")

    if not isinstance(spec["columns"], list):
        raise SpecError("columns must be an array")
    for index, column in enumerate(spec["columns"]):
        if not isinstance(column, dict):
            raise SpecError(f"columns[{index}] must be an object")
        _finite_number(column.get("x_m"), f"columns[{index}].x_m")
        _finite_number(column.get("y_m"), f"columns[{index}].y_m")
        _positive_number(column.get("width_m"), f"columns[{index}].width_m")
        _positive_number(column.get("depth_m"), f"columns[{index}].depth_m")

    if not isinstance(spec["storeys"], list) or not spec["storeys"]:
        raise SpecError("storeys must be a non-empty array")
    previous_elevation = None
    for index, storey in enumerate(spec["storeys"]):
        if not isinstance(storey, dict):
            raise SpecError(f"storeys[{index}] must be an object")
        elevation = _finite_number(
            storey.get("elevation_m"), f"storeys[{index}].elevation_m"
        )
        height = _positive_number(
            storey.get("height_m"), f"storeys[{index}].height_m"
        )
        if previous_elevation is not None and elevation < previous_elevation:
            raise SpecError("storey elevations must be in ascending order")
        previous_elevation = elevation + height

    material = spec["material"]
    if not isinstance(material, dict):
        raise SpecError("material must be an object")
    for name in ("concrete_grade", "reinforcement_grade"):
        if not isinstance(material.get(name), str) or not material[name].strip():
            raise SpecError(f"material.{name} must be a non-empty string")

    return spec


def load_spec(input_path: str | None) -> dict[str, Any]:
    if input_path:
        try:
            with open(input_path, "r", encoding="utf-8") as source:
                spec = json.load(source)
        except OSError as error:
            raise SpecError(f"failed to read JSON input: {error}") from error
        except json.JSONDecodeError as error:
            raise SpecError(f"invalid JSON input: {error}") from error
    else:
        try:
            spec = json.load(sys.stdin)
        except json.JSONDecodeError as error:
            raise SpecError(f"invalid JSON input: {error}") from error

    if not isinstance(spec, dict):
        raise SpecError("JSON input must contain an object")
    return validate_spec(spec)


def _axis2_placement(model: ifcopenshell.file, x: float, y: float, z: float):
    return model.create_entity(
        "IfcAxis2Placement3D",
        model.create_entity("IfcCartesianPoint", (x, y, z)),
        model.create_entity("IfcDirection", (0.0, 0.0, 1.0)),
        model.create_entity("IfcDirection", (1.0, 0.0, 0.0)),
    )


def _box_representation(
    model: ifcopenshell.file,
    body_context,
    name: str,
    x: float,
    y: float,
    z: float,
    x_size: float,
    y_size: float,
    z_size: float,
):
    profile = model.create_entity(
        "IfcRectangleProfileDef",
        "AREA",
        name,
        _axis2_placement(model, 0.0, 0.0, 0.0),
        x_size,
        y_size,
    )
    extrusion = model.create_entity(
        "IfcExtrudedAreaSolid",
        profile,
        _axis2_placement(model, x, y, z),
        model.create_entity("IfcDirection", (0.0, 0.0, 1.0)),
        z_size,
    )
    representation = model.create_entity(
        "IfcShapeRepresentation",
        body_context,
        "Body",
        "SweptSolid",
        [extrusion],
    )
    return model.create_entity(
        "IfcProductDefinitionShape",
        None,
        None,
        [representation],
    )


def _set_material(model: ifcopenshell.file, element, grade: str, role: str):
    material = model.create_entity("IfcMaterial", grade)
    association = model.create_entity(
        "IfcRelAssociatesMaterial",
        ifcopenshell.guid.new(),
        None,
        f"{role} M25/steel material",
        None,
        [element],
        material,
    )
    return association


def build_ifc(spec: dict[str, Any]) -> ifcopenshell.file:
    spec = validate_spec(spec)
    model = ifcopenshell.file(schema="IFC4")

    project = create_entity(
        model, ifc_class="IfcProject", name=spec["project_name"]
    )
    assign_unit(
        model,
        length={"is_metric": True, "raw": "METERS"},
        area={"is_metric": True, "raw": "METERS"},
        volume={"is_metric": True, "raw": "METERS"},
    )
    project.UnitsInContext = model.by_type("IfcUnitAssignment")[0]

    context = add_context(
        model,
        context_type="Model",
        context_identifier="",
        target_view="MODEL_VIEW",
    )
    body_context = add_context(
        model,
        context_type="Model",
        context_identifier="Body",
        target_view="MODEL_VIEW",
        parent=context,
    )

    site = create_entity(model, ifc_class="IfcSite", name="Building Site")
    building = create_entity(model, ifc_class="IfcBuilding", name="Building")
    assign_object(model, products=[site], relating_object=project)
    assign_object(model, products=[building], relating_object=site)

    storey_entities = []
    for index, storey in enumerate(spec["storeys"]):
        name = str(storey.get("name") or f"Storey {index + 1}")
        elevation = float(storey["elevation_m"])
        entity = create_entity(model, ifc_class="IfcBuildingStorey", name=name)
        entity.Elevation = elevation
        assign_object(model, products=[entity], relating_object=building)
        storey_entities.append(entity)

    plot = spec["plot"]
    plot_length = float(plot["length_m"])
    plot_width = float(plot["width_m"])
    material = spec["material"]

    for storey_index, storey_entity in enumerate(storey_entities):
        elevation = float(spec["storeys"][storey_index]["elevation_m"])
        height = float(spec["storeys"][storey_index]["height_m"])

        slab = create_entity(model, ifc_class="IfcSlab", name=f"Slab {storey_index + 1}")
        slab.Representation = _box_representation(
            model,
            body_context,
            "Slab",
            0.0,
            0.0,
            elevation,
            plot_length,
            plot_width,
            0.15,
        )
        slab.ObjectPlacement = _axis2_placement(model, 0.0, 0.0, elevation)
        _set_material(model, slab, material["concrete_grade"], "Concrete slab")
        assign_object(model, products=[slab], relating_object=storey_entity)

        for column in spec["columns"]:
            width = float(column["width_m"])
            depth = float(column["depth_m"])
            x = float(column["x_m"])
            y = float(column["y_m"])
            column_id = str(column.get("id") or f"C{len(model.by_type('IfcColumn')) + 1}")
            element = create_entity(
                model,
                ifc_class="IfcColumn",
                predefined_type="COLUMN",
                name=column_id,
            )
            element.ObjectPlacement = _axis2_placement(model, x, y, elevation)
            element.Representation = _box_representation(
                model,
                body_context,
                column_id,
                x - (width / 2.0),
                y - (depth / 2.0),
                elevation,
                width,
                depth,
                height,
            )
            _set_material(model, element, material["concrete_grade"], "Concrete column")
            assign_object(model, products=[element], relating_object=storey_entity)

        x_values = sorted(set(float(value) for value in spec["grid_axes"]["x_m"]))
        y_values = sorted(set(float(value) for value in spec["grid_axes"]["y_m"]))
        if len(x_values) >= 2:
            for y in y_values:
                beam = create_entity(model, ifc_class="IfcBeam", name=f"B-X-{storey_index}-{y}")
                beam.ObjectPlacement = _axis2_placement(
                    model, x_values[0], y, elevation
                )
                beam.Representation = _box_representation(
                    model,
                    body_context,
                    "Beam",
                    x_values[0],
                    y - 0.115,
                    elevation,
                    x_values[-1] - x_values[0],
                    0.23,
                    0.45,
                )
                _set_material(model, beam, material["concrete_grade"], "Concrete beam")
                assign_object(model, products=[beam], relating_object=storey_entity)
        if len(y_values) >= 2:
            for x in x_values:
                beam = create_entity(model, ifc_class="IfcBeam", name=f"B-Y-{storey_index}-{x}")
                beam.ObjectPlacement = _axis2_placement(
                    model, x, y_values[0], elevation
                )
                beam.Representation = _box_representation(
                    model,
                    body_context,
                    "Beam",
                    x - 0.115,
                    y_values[0],
                    elevation,
                    0.23,
                    y_values[-1] - y_values[0],
                    0.45,
                )
                _set_material(model, beam, material["concrete_grade"], "Concrete beam")
                assign_object(model, products=[beam], relating_object=storey_entity)

    return model


def export_ifc(spec: dict[str, Any], output_path: str) -> None:
    model = build_ifc(spec)
    try:
        model.write(output_path)
    except OSError as error:
        raise SpecError(f"failed to write IFC output: {error}") from error


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Convert an AEC Core ProjectSpec JSON file to IFC4."
    )
    parser.add_argument("json_path", nargs="?", help="ProjectSpec JSON path; defaults to stdin")
    parser.add_argument("output_path", help="Destination .ifc path")
    args = parser.parse_args()

    try:
        spec = load_spec(args.json_path)
        export_ifc(spec, args.output_path)
    except (SpecError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    print(args.output_path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
