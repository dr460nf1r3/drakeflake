function read(model) {
  const request = new XMLHttpRequest();
  request.open("GET", Qt.resolvedUrl("recorded/" + model + ".json"), false);
  request.send();

  return JSON.parse(request.responseText);
}

// The engine of QML has no `Array.flat`.
function joined(lists) {
  return [].concat(...lists);
}

function kindOf(value) {
  if (value === null || value === undefined) return "null";

  if (typeof value !== "object") return typeof value;

  return typeof value.length === "number" ? "list" : "object";
}

// A fake can hand out a QtObject in place of JSON, so that its values can change one by one.
function keysOf(value) {
  return Object.keys(value).filter(
    (key) => key !== "objectName" && typeof value[key] !== "function",
  );
}

// What the examples of one place have in common. No kind means that any value fits.
function shapeOf(examples) {
  if (examples.length === 0) return { kinds: [], members: {} };

  const objects = examples.filter((each) => kindOf(each) === "object");
  const lists = examples.filter((each) => kindOf(each) === "list");
  const names = [...new Set(joined(objects.map((each) => Object.keys(each))))];

  // Names that are no identifiers come from the user, such as a path or a package.
  const isMap = names.some((name) => !/^[A-Za-z_]\w*$/.test(name));

  const members = {};

  for (const name of isMap ? [] : names) {
    const holders = objects.filter((each) => name in each);
    members[name] = shapeOf(holders.map((each) => each[name]));
    members[name].always = holders.length === objects.length;
  }

  return {
    kinds: [...new Set(examples.map(kindOf))].filter(
      (kind, _, all) => kind !== "null" || all.length > 1,
    ),
    nullable: examples.some((each) => each === null),
    items: shapeOf(joined(lists)),
    members: members,
    values: isMap
      ? shapeOf(joined(objects.map((each) => Object.values(each))))
      : null,
  };
}

function differences(shape, value, path) {
  const kind = kindOf(value);

  if (shape.kinds.length === 0) return [];

  if (!shape.kinds.includes(kind))
    return [path + " is " + kind + ", not " + shape.kinds.join(" or ")];

  if (kind === "list")
    return joined(
      Array.from(value).map((each, at) =>
        differences(shape.items, each, path + "[" + at + "]"),
      ),
    );

  if (kind !== "object") return [];

  const found = keysOf(value).map((key) => {
    const member = shape.values ?? shape.members[key];
    const name = path + "." + key;

    if (member) return differences(member, value[key], name);

    return Object.keys(shape.members).length > 0 ? [name + " is unknown"] : [];
  });

  return joined(found);
}

function blankOf(shape) {
  if (shape.nullable || shape.kinds.length === 0) return null;

  switch (shape.kinds[0]) {
    case "string":
      return "";
    case "number":
      return 0;
    case "boolean":
      return false;
    case "list":
      return [];
    default:
      return completed(shape, {});
  }
}

// `value` with an empty value for each key that the model always sends.
function completed(shape, value) {
  const kind = kindOf(value);

  if (!shape.kinds.includes(kind)) return value;

  if (kind === "list")
    return Array.from(value).map((each) => completed(shape.items, each));

  if (kind !== "object") return value;

  const full = {};

  for (const key of keysOf(value)) {
    const member = shape.values ?? shape.members[key];
    full[key] = member ? completed(member, value[key]) : value[key];
  }

  for (const [key, member] of Object.entries(shape.members))
    if (member.always && !(key in full)) full[key] = blankOf(member);

  return full;
}
