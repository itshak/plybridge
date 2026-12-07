import Foundation
import ApplicationServices
import AppKit

// Only the exact process launched by this harness is inspected.
func value(_ element: AXUIElement, _ attribute: String) -> CFTypeRef? {
    var result: CFTypeRef?
    return AXUIElementCopyAttributeValue(element, attribute as CFString, &result) == .success ? result : nil
}
func text(_ element: AXUIElement, _ attribute: String) -> String {
    value(element, attribute) as? String ?? ""
}
func descendants(_ root: AXUIElement, limit: Int) -> [[String: Any]] {
    var pending = [root]
    var seen = 0
    var result = [[String: Any]]()
    while !pending.isEmpty && seen < limit {
        let element = pending.removeFirst()
        seen += 1
        result.append([
            "role": text(element, kAXRoleAttribute),
            "title": text(element, kAXTitleAttribute),
            "description": text(element, kAXDescriptionAttribute),
            "value": text(element, kAXValueAttribute),
            "focused": (value(element, kAXFocusedAttribute) as? Bool) ?? false
        ])
        pending += (value(element, kAXChildrenAttribute) as? [AXUIElement]) ?? []
    }
    return result
}
var report: [String: Any] = ["kind": "macOS AX tree, not VoiceOver speech", "trusted": AXIsProcessTrusted(), "result": "blocked"]
guard CommandLine.arguments.count == 3 else {
    fputs("Usage: ax-smoke <binary> <output.json>\n", stderr)
    exit(2)
}
let binary = URL(fileURLWithPath: CommandLine.arguments[1]).standardizedFileURL
let output = URL(fileURLWithPath: CommandLine.arguments[2])
func writeReport() {
    if let data = try? JSONSerialization.data(withJSONObject: report, options: [.prettyPrinted, .sortedKeys]) {
        try? data.write(to: output, options: .atomic)
        print(String(data: data, encoding: .utf8) ?? "")
    }
}
report["binary"] = binary.lastPathComponent
guard AXIsProcessTrusted() else {
    report["reason"] = "User must grant Accessibility permission to the responsible local test runner"
    writeReport()
    exit(3)
}
let process = Process()
process.executableURL = binary
do {
    try process.run()
    defer { if process.isRunning { process.terminate() } }
    let started = Date()
    let app = AXUIElementCreateApplication(process.processIdentifier)
    var windows = [AXUIElement]()
    while Date().timeIntervalSince(started) < 30 && process.isRunning {
        windows = (value(app, kAXWindowsAttribute) as? [AXUIElement]) ?? []
        if !windows.isEmpty { break }
        Thread.sleep(forTimeInterval: 0.2)
    }
    if windows.isEmpty {
        report["reason"] = "No accessible window discovered"
    } else {
        report["window_ms"] = Int(Date().timeIntervalSince(started) * 1000)
        report["tree"] = windows.flatMap { descendants($0, limit: 500) }
        report["result"] = "tested"
    }
} catch { report["reason"] = String(describing: error) }
writeReport()
