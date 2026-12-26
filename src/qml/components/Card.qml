pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

// drakeflake-lint: allow(no-bare-component) This is the wrapper.
Kirigami.AbstractCard {
    id: card

    background: CardBackground {
        hovered: card.showClickFeedback && card.hovered
        pressed: card.showClickFeedback && card.down
    }
}
