// The guest owns input handling and the entire screen. This window only carries
// matrix closures and displays 640x200 samples from the emulated DVI.
import AppKit
import AudioToolbox

// A disconnected Mac audio device must never stall the emulated CPUs.
final class Speaker {
    private var queue: AudioQueueRef?
    private let lock = NSLock()
    private var available = [AudioQueueBufferRef]()
    private var playing = false
    init() {
        var format = AudioStreamBasicDescription(mSampleRate: 48000,
            mFormatID: kAudioFormatLinearPCM, mFormatFlags: kAudioFormatFlagIsFloat | kAudioFormatFlagIsPacked,
            mBytesPerPacket: 4, mFramesPerPacket: 1, mBytesPerFrame: 4,
            mChannelsPerFrame: 1, mBitsPerChannel: 32, mReserved: 0)
        guard AudioQueueNewOutput(&format, { context, _, buf in
            let speaker = Unmanaged<Speaker>.fromOpaque(context!).takeUnretainedValue()
            speaker.lock.lock()
            speaker.available.append(buf)
            speaker.lock.unlock()
        }, Unmanaged.passUnretained(self).toOpaque(), nil, nil, 0, &queue) == noErr,
        let queue else { return }
        for _ in 0..<4 {
            var buffer: AudioQueueBufferRef?
            if AudioQueueAllocateBuffer(queue, 3200, &buffer) == noErr { available.append(buffer!) }
        }
    }
    func send(_ ptr: UnsafeRawPointer) {
        guard let queue else { return }
        lock.lock()
        let slot = available.popLast()
        lock.unlock()
        guard let slot else { return }
        memcpy(slot.pointee.mAudioData, ptr, 3200)
        slot.pointee.mAudioDataByteSize = 3200
        if AudioQueueEnqueueBuffer(queue, slot, 0, nil) == noErr && !playing {
            playing = AudioQueueStart(queue, nil) == noErr
        }
    }
    deinit {
        if let queue { AudioQueueDispose(queue, true) }
    }
}

final class DockView: NSView {
    let guest = Process()
    let requests = Pipe()
    let replies = Pipe()
    private let audioWorker = DispatchQueue(label: "DROP100.audio")
    private let capacity = DispatchSemaphore(value: 2)
    private lazy var speaker = Speaker()
    let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 640, pixelsHigh: 200,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: 2560, bitsPerPixel: 32)!
    let smoke = CommandLine.arguments.contains("--smoke")
    var frameIndex = 0
    var held: UInt16 = 0
    var pressed: UInt16 = 0
    var timer: Timer?
    let codes: [UInt16] = [0,2,13,1,6,7,49,35,46,12,16,45,8,38,40,36]
    override var acceptsFirstResponder: Bool { true }
    override func keyDown(with event: NSEvent) {
        if let i = codes.firstIndex(of: event.keyCode == 76 ? 36 : event.keyCode), !event.isARepeat {
            held |= 1 << i
            pressed |= 1 << i
        }
    }
    override func keyUp(with event: NSEvent) {
        if let i = codes.firstIndex(of: event.keyCode == 76 ? 36 : event.keyCode) { held &= ~(1 << i) }
    }
    func start() throws {
        guest.executableURL = URL(fileURLWithPath: FileManager.default.currentDirectoryPath + "/target/release/drop")
        guest.arguments = ["play"]
        guest.standardInput = requests
        guest.standardOutput = replies
        try guest.run()
        requests.fileHandleForReading.closeFile()
        replies.fileHandleForWriting.closeFile()
        timer = Timer.scheduledTimer(withTimeInterval: 1/60, repeats: true) { [weak self] _ in self?.tick() }
    }
    func tick() {
        if window?.isKeyWindow != true { held = 0; pressed = 0 }
        var value = (held | pressed).littleEndian
        if smoke {
            value = [5:64, 14:1, 18:4, 22:8, 26:2, 31:64, 45:512, 55:1024][frameIndex] ?? 0
            frameIndex += 1
            precondition(frameIndex < 100)
        }
        pressed = 0
        do {
            try requests.fileHandleForWriting.write(contentsOf: Data(bytes: &value, count: 2))
        } catch { NSApp.terminate(nil); return }
        var packet = Data()
        while packet.count < 131200 {
            let part = replies.fileHandleForReading.readData(ofLength: 131200 - packet.count)
            if part.isEmpty {
                if smoke && frameIndex > 55 { print("Mac launcher completed", frameIndex, "frames") }
                NSApp.terminate(nil)
                return
            }
            packet.append(part)
        }
        packet.withUnsafeBytes { (raw: UnsafeRawBufferPointer) in
            bitmap.bitmapData!.withMemoryRebound(to: UInt32.self, capacity: 128000) { p in
                for i in 0..<128000 { p[i] = raw[i] == 0 ? 0xffa0e4ff : 0xff0c0f10 }
            }
            if capacity.wait(timeout: .now()) == .success {
                let pcm = packet.suffix(3200)
                audioWorker.async { [self] in
                    pcm.withUnsafeBytes { speaker.send($0.baseAddress!) }
                    capacity.signal()
                }
            }
        }
        if smoke && frameIndex == 44 {
            try! bitmap.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath:"build/mac.png"))
        }
        needsDisplay = true
    }
    override func draw(_ dirtyRect: NSRect) {
        NSGraphicsContext.current?.imageInterpolation = .none
        bitmap.draw(in: bounds)
    }
}
final class Delegate: NSObject, NSApplicationDelegate {
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}
let app = NSApplication.shared
let delegate = Delegate()
app.delegate = delegate
app.setActivationPolicy(.regular)
let frame = NSRect(x:0,y:0,width:960,height:720)
let window = NSWindow(contentRect: frame, styleMask:[.titled,.closable,.resizable,.miniaturizable],
                      backing:.buffered, defer:false)
window.title = "DROP100   •   Model 100 + Disk/Video Interface"
window.contentAspectRatio = NSSize(width:4,height:3)
window.contentMinSize = NSSize(width:640,height:480)
let view = DockView(frame: frame)
window.contentView = view
window.center()
window.makeKeyAndOrderFront(nil)
window.makeFirstResponder(view)
app.activate(ignoringOtherApps:true)
try view.start()
app.run()
