  # The module system unwraps only the outermost properties of a definition.
  plain = v:
    let kind = v._type or ""; in
    if !(builtins.isAttrs v) then [ v ]
    else if kind == "if" then (if v.condition then plain v.content else [ ])
    else if kind == "merge" then builtins.concatMap plain v.contents
    else if kind == "override" || kind == "order" then plain v.content
    else if v ? data && v ? before && v ? after then plain v.data
    else [ v ];
