.pragma library

const makers = {
    amd: "AMD",
    intel: "Intel",
    nvidia: "NVIDIA"
};

// What is known of the hardware, as labels and values. What is unknown is left out.
function rows(facts) {
    const all = [[facts.virtual ? qsTranslate("HardwareCheck", "Virtual machine:") : facts.laptop ? qsTranslate("HardwareCheck", "Laptop:") : qsTranslate("HardwareCheck", "Computer:"), facts.name], [qsTranslate("HardwareCheck", "Processor:"), makers[facts.cpu] ?? ""], [qsTranslate("HardwareCheck", "Memory:"), facts.memory > 0 ? qsTranslate("HardwareCheck", "%1 GiB").arg(Math.round(facts.memory / 1073741824)) : ""], [qsTranslate("HardwareCheck", "Graphics:"), facts.graphics.map(chip).join(", ")], [qsTranslate("HardwareCheck", "Disks:"), facts.disks.map(disk).join(", ")], [qsTranslate("HardwareCheck", "Start:"), start(facts)], [qsTranslate("HardwareCheck", "TPM:"), facts.tpm > 0 ? qsTranslate("HardwareCheck", "version %1").arg(facts.tpm) : ""], [qsTranslate("HardwareCheck", "Wireless:"), [facts.wireless ? qsTranslate("HardwareCheck", "Wi-Fi") : "", facts.bluetooth ? qsTranslate("HardwareCheck", "Bluetooth") : ""].filter(name => name !== "").join(", ")], [qsTranslate("HardwareCheck", "Battery:"), facts.batteries.join(", ")]];
    return all.filter(row => row[1] !== "").map(row => ({
                label: row[0],
                value: row[1]
            }));
}

function chip(device) {
    return [makers[device.vendor] ?? "", device.id, "(" + device.address + ")"].filter(part => part !== "").join(" ");
}

function disk(entry) {
    const kinds = {
        solid: qsTranslate("HardwareCheck", "SSD"),
        rotating: qsTranslate("HardwareCheck", "hard disk")
    };
    const traits = [kinds[entry.medium] ?? "", entry.trim ? qsTranslate("HardwareCheck", "trim") : ""].filter(trait => trait !== "");
    return traits.length > 0 ? entry.name + " (" + traits.join(", ") + ")" : entry.name;
}

function start(facts) {
    if (facts.firmware === "")
        return "";
    if (facts.firmware === "bios")
        return qsTranslate("HardwareCheck", "BIOS");
    if (facts.secureBoot === "")
        return qsTranslate("HardwareCheck", "UEFI");
    return facts.secureBoot === "on" ? qsTranslate("HardwareCheck", "UEFI, Secure Boot is on") : qsTranslate("HardwareCheck", "UEFI, Secure Boot is off");
}
