// Physical desktop release startup and process-tree RSS; no AX permission needed.
// Run from the artifact root containing <candidate>-macos-latest directories.
// Do not use this measurement as rendering latency or total WebKit memory.
import Foundation
import CoreGraphics
let base = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
func windows(_ pid: Int32) -> Bool {
    (CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String:Any]] ?? []).contains {
        guard ($0[kCGWindowOwnerPID as String] as? Int32) == pid,
              let bounds = $0[kCGWindowBounds as String] as? [String:Double] else { return false }
        return (bounds["Height"] ?? 0) > 150 && (bounds["Width"] ?? 0) > 150
    }
}
func rss(_ pid: Int32) -> Int {
    let p=Process(); p.executableURL=URL(fileURLWithPath:"/bin/ps")
    p.arguments=["-axo","pid=,ppid=,rss="]
    let pipe=Pipe();p.standardOutput=pipe
    try? p.run();let data=pipe.fileHandleForReading.readDataToEndOfFile();p.waitUntilExit()
    let entries=(String(data:data,encoding:.utf8) ?? "").split(separator:"\n").map{$0.split(whereSeparator:{$0.isWhitespace}).compactMap{Int($0)}}.filter{$0.count==3}
    var ids=Set([Int(pid)])
    while true {let old=ids.count;for e in entries where ids.contains(e[1]) {ids.insert(e[0])};if ids.count==old {break}}
    return entries.filter{ids.contains($0[0])}.reduce(0){$0+$1[2]}
}
var results=[[String:Any]]()
let candidates=["gpui","tauri","slint","egui"]
for trial in 0..<3 {
    for c in (0..<4).map({candidates[($0+trial)%4]}) {
        let dir=base.appendingPathComponent(c+"-macos-latest")
        let p=Process();p.executableURL=dir.appendingPathComponent("plybridge-"+c+"-probe");p.currentDirectoryURL=dir
        let log=dir.appendingPathComponent("launch-\(trial).log")
        _ = FileManager.default.createFile(atPath:log.path,contents:nil)
        let f=try FileHandle(forWritingTo:log);p.standardOutput=f;p.standardError=f
        let t=ProcessInfo.processInfo.systemUptime
        do {
            try p.run()
            while p.isRunning && !windows(p.processIdentifier) && ProcessInfo.processInfo.systemUptime-t<15 {Thread.sleep(forTimeInterval:0.05)}
            let visible=p.isRunning && windows(p.processIdentifier)
            let ms=Int((ProcessInfo.processInfo.systemUptime-t)*1000)
            Thread.sleep(forTimeInterval:2)
            let r:[String:Any]=["candidate":c,"trial":trial+1,"window":visible,"discovery_ms":ms,"process_tree_rss_kib":p.isRunning ? rss(p.processIdentifier) : 0,"alive":p.isRunning]
            results.append(r);print(r)
            if p.isRunning {p.terminate()};p.waitUntilExit()
        } catch {results.append(["candidate":c,"trial":trial+1,"error":String(describing:error)])}
        try? f.close();Thread.sleep(forTimeInterval:0.4)
    }
}
try JSONSerialization.data(withJSONObject:results,options:[.prettyPrinted,.sortedKeys]).write(to:base.appendingPathComponent("mac-launch-release.json"))
