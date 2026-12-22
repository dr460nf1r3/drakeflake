.pragma library

// A message fades in after it turns visible, so a picture taken at once shows an empty strip.
function settled(message) {
    return message !== null && message.visible && message.opacity === 1 && !message.animating;
}

// A step that takes the picture once `message` is fully shown.
function withMessage(test, name, message) {
    return {
        name: "screenshot " + name,
        timeout: 10000,
        until: () => settled(message()),
        then: () => test.shot(name),
        delay: 300
    };
}

function withBanner(test, name, objectName) {
    return withMessage(test, name, () => test.findChild(test.app.pageStack.items[0], objectName));
}
