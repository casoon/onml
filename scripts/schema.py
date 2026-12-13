"""Generate versioned editor and tooling contracts from the Rust metadata."""

import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from xml.etree import ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
LANG = "[a-zA-Z]{2,3}(-[a-zA-Z0-9]{1,8})*"
NONEMPTY = r".*\S.*"
DECIMAL = r"[+-]?[0-9]+(\.[0-9]+)?"
INTEGER = "-?[0-9]{1,15}"
OPTIONAL = ("styles", "author", "source")
PATH_PATTERN = r"[^/:?#%\\]+(/[^/:?#%\\]+)*[.]onml"
XS = "http://www.w3.org/2001/XMLSchema"


def add(parent, tag, **attrs):
    return ET.SubElement(parent, "xs:" + tag, attrs)


def xsd(data):
    ns = data["namespace"]
    root = ET.Element(
        "xs:schema",
        {
            "xmlns:xs": XS,
            "xmlns:o": ns,
            "targetNamespace": ns,
            "elementFormDefault": "qualified",
            "version": data["version"],
        },
    )

    def restrict(name, base="string", **facets):
        node = add(root, "simpleType", name=name)
        rule = add(node, "restriction", base="xs:" + base)
        for key, value in facets.items():
            add(rule, key, value=str(value))
        return rule

    restrict(
        "identifier", pattern=data["id_pattern"][1:-1], maxLength=data["max_id_length"]
    )
    restrict("image", pattern=data["image_path"][1:-1])
    restrict("percent", "integer", minInclusive=1, maxInclusive=100)
    restrict("path", pattern=PATH_PATTERN)
    restrict("language", pattern=LANG)
    restrict("nonempty", pattern=NONEMPTY)
    restrict(
        "delay",
        "integer",
        minInclusive=data["pause_ms"]["min"],
        maxInclusive=data["pause_ms"]["max"],
        pattern=INTEGER,
    )
    for name, values in [
        ("align", ["left", "center", "right"]),
        ("speak", ["true", "false"]),
        ("level", data["em_levels"]),
        ("alphabet", data["alphabets"]),
        ("emotion", data["emotions"]["paths"]),
    ]:
        rule = restrict(name)
        for value in values:
            add(rule, "enumeration", value=value)

    types = {
        "enum:emotion": "o:emotion",
        "enum:alphabet": "o:alphabet",
        "image": "o:image",
        "integer:percent": "o:percent",
        "enum:align": "o:align",
        "path": "o:path",
        "bool": "o:speak",
        "enum:em_level": "o:level",
        "lang": "o:language",
        "integer:pause_ms": "o:delay",
        "text": "xs:string",
        "version": "xs:string",
    }
    for kind in ("id", "token", "ref:role", "ref:style", "ref:item"):
        types[kind] = "o:identifier"
    for r in data["parameter_ranges"]:
        restrict(
            r["name"],
            "decimal",
            minInclusive=r["min"],
            maxInclusive=r["max"],
            pattern=DECIMAL,
        )
        types["number:" + r["name"]] = "o:" + r["name"]

    for element in data["elements"]:
        name = element["name"]
        node = add(root, "complexType", name=name)
        content = element["content"]
        if content == "text":
            base = "xs:string" if name in ("source", "author") else "o:nonempty"
            node = add(add(node, "simpleContent"), "extension", base=base)
        if content == "inline":
            node.set("mixed", "true")
        if element["children"]:
            if name in ("book", "meta"):
                group = add(node, "sequence" if name == "book" else "all")
            else:
                group = add(
                    node,
                    "choice",
                    minOccurs="1" if name in ("roles", "list") else "0",
                    maxOccurs="1" if name == "item" else "unbounded",
                )
            for child in element["children"]:
                if child in data["roots"]:
                    add(group, "element", ref="o:" + child)
                    continue
                part = add(group, "element", name=child, type="o:" + child)
                if child in OPTIONAL:
                    part.set("minOccurs", "0")
        for a in element["attributes"]:
            if a["kind"] == "namespace":
                continue
            attr = a["name"]
            typ = types[a["kind"]]
            if attr in ("name", "as", "ph", "reason", "alt", "caption") or (
                name in ("list", "chapter") and attr == "title"
            ):
                typ = "o:nonempty"
            spec = add(node, "attribute", name=attr, type=typ)
            if a["required"]:
                spec.set("use", "required")
            if attr == "version":
                spec.set("fixed", data["version"])
            if attr == "speak":
                spec.set("default", "true")

    collection = add(root, "element", name="list", type="o:list")
    for kind, keyname, attr in [
        ("key", "itemIds", "id"),
        ("keyref", "nextIds", "next"),
    ]:
        key = add(collection, kind, name=keyname)
        if kind == "keyref":
            key.set("refer", "o:itemIds")
        add(key, "selector", xpath="o:item")
        add(key, "field", xpath="@" + attr)
    book = add(root, "element", name="book", type="o:book")
    for kind, name, selector, field in [
        ("unique", "ids", ".//*", "@id"),
        ("key", "roles", "o:roles/o:role", "@id"),
        ("keyref", "speakers", ".//o:say|.//o:heading", "@role"),
    ]:
        key = add(book, kind, name=name)
        if kind == "keyref":
            key.set("refer", "o:roles")
        add(key, "selector", xpath=selector)
        add(key, "field", xpath=field)
    ET.indent(root)
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        + ET.tostring(root, encoding="unicode")
        + "\n"
    )


def rng(data):
    root = ET.Element(
        "grammar",
        {
            "xmlns": "http://relaxng.org/ns/structure/1.0",
            "ns": data["namespace"],
            "datatypeLibrary": "http://www.w3.org/2001/XMLSchema-datatypes",
        },
    )
    node = ET.SubElement
    roots = node(node(root, "start"), "choice")
    for name in data["roots"]:
        node(roots, "ref", name=name)
    ranges = {r["name"]: r for r in data["parameter_ranges"]}

    def datatype(parent, typ, **facets):
        item = node(parent, "data", type=typ)
        for key, value in facets.items():
            node(item, "param", name=key).text = str(value)

    for element in data["elements"]:
        name = element["name"]
        body = node(node(root, "define", name=name), "element", name=name)
        for a in element["attributes"]:
            kind, attr = a["kind"], a["name"]
            if kind in ("namespace", "path"):
                continue
            parent = body if a["required"] else node(body, "optional")
            field = node(parent, "attribute", name=attr, ns="")
            if kind == "version":
                node(field, "value", type="string").text = data["version"]
            elif kind in ("token", "id", "ref:role", "ref:style", "ref:item"):
                datatype(
                    field,
                    "string",
                    pattern=data["id_pattern"][1:-1],
                    maxLength=data["max_id_length"],
                )
            elif kind == "image":
                datatype(field, "string", pattern=data["image_path"][1:-1])
            elif kind == "integer:percent":
                datatype(field, "integer", minInclusive=1, maxInclusive=100)
            elif kind == "enum:align":
                choice = node(field, "choice")
                for value in ("left", "center", "right"):
                    node(choice, "value", type="string").text = value
            elif kind == "lang":
                datatype(field, "string", pattern=LANG)
            elif kind in ("bool", "enum:em_level", "enum:alphabet", "enum:emotion"):
                values = (
                    ["true", "false"]
                    if kind == "bool"
                    else data["emotions"]["paths"]
                    if kind == "enum:emotion"
                    else data["alphabets"]
                    if kind == "enum:alphabet"
                    else data["em_levels"]
                )
                choice = node(field, "choice")
                for value in values:
                    node(choice, "value", type="string").text = value
            elif kind.startswith("number:") or kind == "integer:pause_ms":
                integer = kind == "integer:pause_ms"
                limits = data["pause_ms"] if integer else ranges[attr]
                datatype(
                    field,
                    "integer" if integer else "decimal",
                    minInclusive=limits["min"],
                    maxInclusive=limits["max"],
                    pattern=INTEGER if integer else DECIMAL,
                )
            elif kind == "text":
                if attr in ("name", "as", "ph", "reason", "alt", "caption") or (
                    name in ("list", "chapter") and attr == "title"
                ):
                    datatype(field, "string", pattern=NONEMPTY)
                else:
                    node(field, "text")
            else:
                raise ValueError(kind)

        if name == "item":
            choice = node(body, "choice")
            datatype(
                node(choice, "attribute", name="href", ns=""),
                "string",
                pattern=PATH_PATTERN,
            )
            for child in element["children"]:
                node(choice, "ref", name=child)
        elif element["content"] == "empty":
            node(body, "empty")
        elif element["content"] == "text":
            if name in ("source", "author"):
                node(body, "text")
            else:
                datatype(body, "string", pattern=NONEMPTY)
        else:
            if element["content"] == "inline":
                body = node(body, "mixed")
            if name == "meta":
                body = node(body, "interleave")
            elif name != "book":
                body = node(
                    node(
                        body, "oneOrMore" if name in ("roles", "list") else "zeroOrMore"
                    ),
                    "choice",
                )
            for child in element["children"]:
                parent = node(body, "optional") if child in OPTIONAL else body
                node(parent, "ref", name=child)
    ET.indent(root)
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        + ET.tostring(root, encoding="unicode")
        + "\n"
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    data = json.loads(
        subprocess.check_output(
            ["cargo", "run", "--locked", "--quiet", "--", "schema", "--json"], cwd=ROOT
        )
    )
    folder = ROOT / "site" / "public" / "schema" / data["version"]
    files = {
        "onml.rng": rng(data),
        "onml.xsd": xsd(data),
        "onml.json": json.dumps(data, ensure_ascii=False, indent=2) + "\n",
    }

    def run(*args):
        return subprocess.check_output(
            ["cargo", "run", "--locked", "--quiet", "--", *args], cwd=ROOT, text=True
        )

    for name in ("author", "capability", "list"):
        files[name + ".schema.json"] = (
            json.dumps(json.loads(run(name + "-schema")), indent=2, ensure_ascii=False)
            + "\n"
        )
    for name in ("dialog", "video", "audiobook"):
        files[name + ".onml"] = run("create", folder / (name + ".json"))
    files["parts.onml"] = run("create-list", folder / "parts.json")
    with TemporaryDirectory() as tmp:
        base = Path(tmp)
        for name in ("dialog.onml", "audiobook.onml"):
            (base / name).write_text(files[name])
        for name in ("collection.onml", "parts/quay.onml"):
            (base / name).parent.mkdir(exist_ok=True)
            (base / name).write_bytes((folder / name).read_bytes())
        files["standalone.onml"] = run("bundle", base / "collection.onml")
        for view in ("xhtml", "ssml"):
            files["dialog." + view] = run(view, base / "dialog.onml")
    for name, text in files.items():
        path = folder / name
        if args.check:
            if not path.exists() or path.read_text() != text:
                raise SystemExit(f"Out of date: {path}")
        else:
            folder.mkdir(exist_ok=True)
            path.write_text(text)


if __name__ == "__main__":
    main()
