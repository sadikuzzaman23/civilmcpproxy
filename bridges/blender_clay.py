#!/usr/bin/env python3

import argparse
import json
import math
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any


class PreviewError(ValueError):
    pass


@dataclass(frozen=True)
class Box:
    name: str
    location: tuple[float, float, float]
    dimensions: tuple[float, float, float]
    material: str
    rotation_z: float = 0.0


def _number(value: Any, name: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise PreviewError(f"{name} must be a number")
    result = float(value)
    if not math.isfinite(result):
        raise PreviewError(f"{name} must be finite")
    return result


def _positive(value: Any, name: str) -> float:
    result = _number(value, name)
    if result <= 0.0:
        raise PreviewError(f"{name} must be greater than zero")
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
        raise PreviewError(f"missing required fields: {', '.join(missing)}")
    if not isinstance(spec["project_name"], str) or not spec["project_name"].strip():
        raise PreviewError("project_name must be a non-empty string")

    plot = spec["plot"]
    if not isinstance(plot, dict):
        raise PreviewError("plot must be an object")
    plot_length = _positive(plot.get("length_m"), "plot.length_m")
    plot_width = _positive(plot.get("width_m"), "plot.width_m")

    setbacks = spec["setbacks"]
    if not isinstance(setbacks, dict):
        raise PreviewError("setbacks must be an object")
    front = _number(setbacks.get("front_m"), "setbacks.front_m")
    rear = _number(setbacks.get("rear_m"), "setbacks.rear_m")
    side = _number(setbacks.get("side_m"), "setbacks.side_m")
    if min(front, rear, side) < 0.0:
        raise PreviewError("setbacks must be non-negative")
    if front + rear >= plot_length or 2.0 * side >= plot_width:
        raise PreviewError("setbacks leave no positive buildable area")

    grid_axes = spec["grid_axes"]
    if not isinstance(grid_axes, dict):
        raise PreviewError("grid_axes must be an object")
    for axis in ("x_m", "y_m"):
        values = grid_axes.get(axis)
        if not isinstance(values, list) or not values:
            raise PreviewError(f"grid_axes.{axis} must be a non-empty array")
        for index, value in enumerate(values):
            _number(value, f"grid_axes.{axis}[{index}]")

    columns = spec["columns"]
    if not isinstance(columns, list):
        raise PreviewError("columns must be an array")
    for index, column in enumerate(columns):
        if not isinstance(column, dict):
            raise PreviewError(f"columns[{index}] must be an object")
        _number(column.get("x_m"), f"columns[{index}].x_m")
        _number(column.get("y_m"), f"columns[{index}].y_m")
        _positive(column.get("width_m"), f"columns[{index}].width_m")
        _positive(column.get("depth_m"), f"columns[{index}].depth_m")
        _number(column.get("rotation_deg", 0.0), f"columns[{index}].rotation_deg")

    storeys = spec["storeys"]
    if not isinstance(storeys, list) or not storeys:
        raise PreviewError("storeys must be a non-empty array")
    previous_top = None
    for index, storey in enumerate(storeys):
        if not isinstance(storey, dict):
            raise PreviewError(f"storeys[{index}] must be an object")
        elevation = _number(
            storey.get("elevation_m"), f"storeys[{index}].elevation_m"
        )
        height = _positive(storey.get("height_m"), f"storeys[{index}].height_m")
        if previous_top is not None and elevation < previous_top:
            raise PreviewError("storeys must not overlap and must be ordered by elevation")
        previous_top = elevation + height

    material = spec["material"]
    if not isinstance(material, dict):
        raise PreviewError("material must be an object")
    for name in ("concrete_grade", "reinforcement_grade"):
        if not isinstance(material.get(name), str) or not material[name].strip():
            raise PreviewError(f"material.{name} must be a non-empty string")
    return spec


def load_spec(path: Path) -> dict[str, Any]:
    try:
        with path.open("r", encoding="utf-8") as source:
            spec = json.load(source)
    except OSError as error:
        raise PreviewError(f"failed to read ProjectSpec '{path}': {error}") from error
    except json.JSONDecodeError as error:
        raise PreviewError(f"invalid ProjectSpec JSON '{path}': {error}") from error
    if not isinstance(spec, dict):
        raise PreviewError("ProjectSpec JSON must contain an object")
    return validate_spec(spec)


def _box(
    name: str,
    x: float,
    y: float,
    z: float,
    width: float,
    depth: float,
    height: float,
    material: str,
    rotation_z: float = 0.0,
) -> Box:
    return Box(
        name=name,
        location=(x, y, z),
        dimensions=(width, depth, height),
        material=material,
        rotation_z=rotation_z,
    )


def build_geometry(spec: dict[str, Any]) -> list[Box]:
    spec = validate_spec(spec)
    plot_width = float(spec["plot"]["width_m"])
    plot_length = float(spec["plot"]["length_m"])
    front = float(spec["setbacks"]["front_m"])
    rear = float(spec["setbacks"]["rear_m"])
    side = float(spec["setbacks"]["side_m"])
    boxes = [
        _box(
            "Plot",
            plot_width / 2.0,
            plot_length / 2.0,
            -0.04,
            plot_width,
            plot_length,
            0.08,
            "ground",
        )
    ]

    border_width = 0.06
    for name, x, y, width, depth in (
        ("PlotFront", plot_width / 2.0, 0.0, plot_width, border_width),
        (
            "PlotRear",
            plot_width / 2.0,
            plot_length,
            plot_width,
            border_width,
        ),
        ("PlotLeft", 0.0, plot_length / 2.0, border_width, plot_length),
        (
            "PlotRight",
            plot_width,
            plot_length / 2.0,
            border_width,
            plot_length,
        ),
    ):
        boxes.append(_box(name, x, y, 0.012, width, depth, 0.024, "boundary"))

    inner_width = plot_width - 2.0 * side
    inner_length = plot_length - front - rear
    if side > 0.0:
        for name, x in (("SetbackLeft", side), ("SetbackRight", plot_width - side)):
            boxes.append(
                _box(
                    name,
                    x,
                    front + inner_length / 2.0,
                    0.014,
                    border_width,
                    inner_length,
                    0.028,
                    "setback",
                )
            )
    if front > 0.0:
        boxes.append(
            _box(
                "SetbackFront",
                side + inner_width / 2.0,
                front,
                0.014,
                inner_width,
                border_width,
                0.028,
                "setback",
            )
        )
    if rear > 0.0:
        boxes.append(
            _box(
                "SetbackRear",
                side + inner_width / 2.0,
                plot_length - rear,
                0.014,
                inner_width,
                border_width,
                0.028,
                "setback",
            )
        )

    x_values = sorted(set(float(value) for value in spec["grid_axes"]["x_m"]))
    y_values = sorted(set(float(value) for value in spec["grid_axes"]["y_m"]))
    for storey_index, storey in enumerate(spec["storeys"]):
        elevation = float(storey["elevation_m"])
        height = float(storey["height_m"])
        storey_name = str(storey.get("name") or f"Storey {storey_index + 1}")

        for column_index, column in enumerate(spec["columns"]):
            name = str(column.get("id") or f"C{column_index + 1}")
            boxes.append(
                _box(
                    f"{name}_{storey_name}",
                    float(column["x_m"]),
                    float(column["y_m"]),
                    elevation + height / 2.0,
                    float(column["width_m"]),
                    float(column["depth_m"]),
                    height,
                    "structure",
                    math.radians(float(column.get("rotation_deg", 0.0))),
                )
            )

        beam_width = 0.23
        beam_height = min(0.45, height)
        beam_z = elevation + height - beam_height / 2.0
        if len(x_values) >= 2:
            x_min, x_max = x_values[0], x_values[-1]
            for y in y_values:
                boxes.append(
                    _box(
                        f"BeamX_{storey_name}_{y:g}",
                        (x_min + x_max) / 2.0,
                        y,
                        beam_z,
                        x_max - x_min,
                        beam_width,
                        beam_height,
                        "structure",
                    )
                )
        if len(y_values) >= 2:
            y_min, y_max = y_values[0], y_values[-1]
            for x in x_values:
                boxes.append(
                    _box(
                        f"BeamY_{storey_name}_{x:g}",
                        x,
                        (y_min + y_max) / 2.0,
                        beam_z,
                        beam_width,
                        y_max - y_min,
                        beam_height,
                        "structure",
                    )
                )

    return boxes


def _material(bpy: Any, name: str, color: tuple[float, float, float, float]):
    material = bpy.data.materials.new(name)
    material.diffuse_color = color
    material.use_nodes = True
    shader = material.node_tree.nodes.get("Principled BSDF")
    if shader is None:
        raise PreviewError("Blender did not provide a Principled BSDF shader")
    shader.inputs["Base Color"].default_value = color
    shader.inputs["Roughness"].default_value = 0.82
    return material


def _look_at(obj: Any, target: tuple[float, float, float]) -> None:
    from mathutils import Vector

    direction = Vector(target) - obj.location
    obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def render_preview(spec: dict[str, Any], output_path: Path, bpy: Any) -> None:
    boxes = build_geometry(spec)
    output_path = output_path.resolve()
    if output_path.suffix.lower() != ".png":
        raise PreviewError("output path must end in .png")
    output_path.parent.mkdir(parents=True, exist_ok=True)

    scene = bpy.context.scene
    for obj in tuple(scene.objects):
        bpy.data.objects.remove(obj, do_unlink=True)

    collection = bpy.data.collections.new("AEC Preview")
    scene.collection.children.link(collection)

    mesh = bpy.data.meshes.new("AEC Shared Unit Cube")
    mesh.from_pydata(
        [
            (-0.5, -0.5, -0.5),
            (0.5, -0.5, -0.5),
            (0.5, 0.5, -0.5),
            (-0.5, 0.5, -0.5),
            (-0.5, -0.5, 0.5),
            (0.5, -0.5, 0.5),
            (0.5, 0.5, 0.5),
            (-0.5, 0.5, 0.5),
        ],
        [],
        [
            (0, 3, 2, 1),
            (4, 5, 6, 7),
            (0, 1, 5, 4),
            (1, 2, 6, 5),
            (2, 3, 7, 6),
            (3, 0, 4, 7),
        ],
    )
    mesh.update()

    materials = {
        "structure": _material(bpy, "AEC Warm Clay", (0.72, 0.61, 0.50, 1.0)),
        "ground": _material(bpy, "AEC Ground", (0.28, 0.30, 0.32, 1.0)),
        "boundary": _material(bpy, "Plot Boundary", (0.08, 0.09, 0.10, 1.0)),
        "setback": _material(bpy, "Setback Line", (0.95, 0.38, 0.10, 1.0)),
    }
    mesh.materials.append(materials["structure"])
    for box in boxes:
        obj = bpy.data.objects.new(box.name, mesh)
        collection.objects.link(obj)
        obj.location = box.location
        obj.dimensions = box.dimensions
        obj.rotation_euler[2] = box.rotation_z
        slot = obj.material_slots[0]
        slot.link = "OBJECT"
        slot.material = materials[box.material]

    width = float(spec["plot"]["width_m"])
    length = float(spec["plot"]["length_m"])
    top = max(
        float(storey["elevation_m"]) + float(storey["height_m"])
        for storey in spec["storeys"]
    )
    span = max(width, length, top, 1.0)
    target = (width / 2.0, length / 2.0, max(top / 2.0, 0.0))

    camera_data = bpy.data.cameras.new("AEC Preview Camera")
    camera = bpy.data.objects.new("AEC Preview Camera", camera_data)
    collection.objects.link(camera)
    camera_data.type = "ORTHO"
    camera_data.ortho_scale = span * 2.5
    camera.location = (
        target[0] + span * 1.2,
        target[1] - span * 1.2,
        target[2] + span,
    )
    _look_at(camera, target)
    scene.camera = camera

    sun_data = bpy.data.lights.new("AEC Sun", type="SUN")
    sun = bpy.data.objects.new("AEC Sun", sun_data)
    collection.objects.link(sun)
    sun_data.energy = 3.0
    sun_data.angle = math.radians(8.0)
    sun.rotation_euler = (math.radians(25), 0.0, math.radians(35))

    world = scene.world
    if world is None:
        world = bpy.data.worlds.new("AEC Preview World")
        scene.world = world
    world.use_nodes = True
    background = world.node_tree.nodes.get("Background")
    if background is not None:
        background.inputs["Color"].default_value = (0.48, 0.50, 0.53, 1.0)
        background.inputs["Strength"].default_value = 0.8

    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.filepath = str(output_path)

    result = bpy.ops.render.render(write_still=True)
    if "FINISHED" not in result or not output_path.is_file():
        raise PreviewError(f"Blender did not produce preview image '{output_path}'")


def main(argv: list[str] | None = None) -> int:
    if argv is None:
        raw_argv = sys.argv
        argv = raw_argv[raw_argv.index("--") + 1 :] if "--" in raw_argv else raw_argv[1:]
    parser = argparse.ArgumentParser(
        description="Render a low-memory clay preview from an AEC ProjectSpec JSON."
    )
    parser.add_argument("spec_json", type=Path, help="ProjectSpec JSON file")
    parser.add_argument("output_png", type=Path, help="Destination PNG path")
    args = parser.parse_args(argv)

    try:
        spec = load_spec(args.spec_json)
        import bpy

        render_preview(spec, args.output_png, bpy)
    except ImportError as error:
        print(
            "error: this script must run inside Blender's Python environment",
            file=sys.stderr,
        )
        return 1
    except (PreviewError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1

    print(args.output_png)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
