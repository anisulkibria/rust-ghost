// cut.swift IN_DIR OUT_DIR: lifts the subject out of every .jpg (Apple Vision), writes a cropped transparent PNG
import CoreImage
import CoreImage.CIFilterBuiltins
import Foundation
import ImageIO
import UniformTypeIdentifiers
import Vision

let args = CommandLine.arguments
let from = URL(fileURLWithPath: args[1]), to = URL(fileURLWithPath: args[2])
let ctx = CIContext()
for f in try FileManager.default.contentsOfDirectory(at: from, includingPropertiesForKeys: nil).filter({ $0.pathExtension == "jpg" }).sorted(by: { $0.path < $1.path }) {
    autoreleasepool {
        guard let image = CIImage(contentsOf: f) else { return }
        let handler = VNImageRequestHandler(ciImage: image)
        let request = VNGenerateForegroundInstanceMaskRequest()
        do {
            try handler.perform([request])
            guard let r = request.results?.first else { print("none", f.lastPathComponent); return }
            let buffer = try r.generateMaskedImage(ofInstances: r.allInstances, from: handler, croppedToInstancesExtent: true)
            let cut = CIImage(cvPixelBuffer: buffer)
            let name = f.deletingPathExtension().lastPathComponent + ".png"
            try ctx.writePNGRepresentation(of: cut, to: to.appendingPathComponent(name), format: .RGBA8, colorSpace: CGColorSpace(name: CGColorSpace.sRGB)!)
            print("ok", name, Int(cut.extent.width), Int(cut.extent.height), r.allInstances.count)
        } catch { print("error", f.lastPathComponent, error.localizedDescription) }
    }
}
