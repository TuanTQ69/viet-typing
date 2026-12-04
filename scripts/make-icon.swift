// Vẽ icon 1024×1024 cho Viet Typing.app.
// Dùng: swift scripts/make-icon.swift <out.png>   (scripts/make-icon.sh gọi tự động)
import AppKit

let out = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "icon.png"
let px = 1024

let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px, bitsPerSample: 8,
    samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)

// Nền: ô vuông bo góc theo lưới icon macOS (824pt, chừa lề 100pt).
let body = NSRect(x: 100, y: 100, width: 824, height: 824)
let shape = NSBezierPath(roundedRect: body, xRadius: 185, yRadius: 185)
NSGradient(
    starting: NSColor(calibratedRed: 0.18, green: 0.42, blue: 0.95, alpha: 1),
    ending: NSColor(calibratedRed: 0.10, green: 0.20, blue: 0.62, alpha: 1))!
    .draw(in: shape, angle: -90)

// Chữ "ệ" — đủ cả dấu mũ lẫn dấu nặng, đặc trưng của tiếng Việt.
let style = NSMutableParagraphStyle()
style.alignment = .center
let attrs: [NSAttributedString.Key: Any] = [
    .font: NSFont.systemFont(ofSize: 560, weight: .bold),
    .foregroundColor: NSColor.white,
    .paragraphStyle: style,
]
let text = NSAttributedString(string: "ệ", attributes: attrs)
let size = text.size()
text.draw(in: NSRect(x: 100, y: 512 - size.height / 2 + 20, width: 824, height: size.height))

NSGraphicsContext.restoreGraphicsState()
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: out))
print("Đã vẽ \(out)")
