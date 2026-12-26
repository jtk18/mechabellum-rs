// cursor [seconds] : print the mouse cursor's location once a second (default 20 seconds).
// Shows whether something else is moving the mouse, which stops a grounds run.
import CoreGraphics
import Foundation

let n = Int(CommandLine.arguments.dropFirst().first ?? "20") ?? 20
let f = DateFormatter()
f.dateFormat = "HH:mm:ss"
for _ in 0..<n {
    let p = CGEvent(source: nil)?.location ?? .zero
    print(f.string(from: Date()), p.x, p.y)
    fflush(stdout)
    sleep(1)
}
