// click <left|right|move> <x> <y> : act at a reference point (2560x1600) of the game window.
// click bounds : print the game window's id and bounds.
import CoreGraphics
import Foundation

func gameWindow() -> (Int, CGRect)? {
    guard let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] else { return nil }
    var best: (Int, CGRect)? = nil
    for w in list {
        guard let owner = w[kCGWindowOwnerName as String] as? String, owner == "Mechabellum",
              let layer = w[kCGWindowLayer as String] as? Int, layer == 0,
              let b = w[kCGWindowBounds as String] as? [String: Double],
              let id = w[kCGWindowNumber as String] as? Int else { continue }
        let r = CGRect(x: b["X"]!, y: b["Y"]!, width: b["Width"]!, height: b["Height"]!)
        if best == nil || r.width * r.height > best!.1.width * best!.1.height { best = (id, r) }
    }
    return best
}

let a = CommandLine.arguments
guard let (id, r) = gameWindow() else { print("no game window"); exit(1) }
if a.count >= 2 && a[1] == "bounds" { print("id \(id) bounds \(r)"); exit(0) }
guard a.count == 4, let x = Double(a[2]), let y = Double(a[3]) else { print("usage: click left|right|move x y"); exit(2) }
// Letterbox the 16:10 reference into the window's content (title bar excluded by the bounds).
// Same rule as grounds: extra height under 20 points is letterbox split top and bottom,
// more (up to 80) is a title bar on top.
let extra = r.height - r.width * 1600.0 / 2560.0
let top = (extra >= 0.5 && extra <= 80.0) ? (extra < 20.0 ? extra / 2 : extra) : 0.0
let scale = r.width / 2560.0
let ox = r.minX
let oy = r.minY + top
let p = CGPoint(x: ox + x * scale, y: oy + y * scale)
let src = CGEventSource(stateID: .hidSystemState)
func post(_ t: CGEventType, _ b: CGMouseButton) {
    CGEvent(mouseEventSource: src, mouseType: t, mouseCursorPosition: p, mouseButton: b)?.post(tap: .cghidEventTap)
}
post(.mouseMoved, .left)
usleep(120_000)
switch a[1] {
case "left": post(.leftMouseDown, .left); usleep(70_000); post(.leftMouseUp, .left)
case "right": post(.rightMouseDown, .right); usleep(70_000); post(.rightMouseUp, .right)
default: break
}
print("\(a[1]) at \(x),\(y) -> screen \(p)")
