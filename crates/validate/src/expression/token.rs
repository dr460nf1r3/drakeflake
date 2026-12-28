use rnix::SyntaxKind;

const MARKS: [(SyntaxKind, char); 11] = [
    (SyntaxKind::TOKEN_ASSIGN, '='),
    (SyntaxKind::TOKEN_COLON, ':'),
    (SyntaxKind::TOKEN_COMMA, ','),
    (SyntaxKind::TOKEN_DOT, '.'),
    (SyntaxKind::TOKEN_L_BRACE, '{'),
    (SyntaxKind::TOKEN_L_BRACK, '['),
    (SyntaxKind::TOKEN_L_PAREN, '('),
    (SyntaxKind::TOKEN_R_BRACE, '}'),
    (SyntaxKind::TOKEN_R_BRACK, ']'),
    (SyntaxKind::TOKEN_R_PAREN, ')'),
    (SyntaxKind::TOKEN_SEMICOLON, ';'),
];

/// rnix names no kind for people. Its own names read well, apart from the marks.
pub(super) fn token_text(kind: SyntaxKind) -> String {
    if let Some((_, mark)) = MARKS.iter().find(|(known, _)| *known == kind) {
        return format!("\"{mark}\"");
    }

    let name = format!("{kind:?}").to_lowercase();

    name.trim_start_matches("token_")
        .trim_start_matches("node_")
        .replace('_', " ")
}
