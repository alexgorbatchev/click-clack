// Cuts the four animals out of friends.png with the macOS foreground matte.
import AppKit
import CoreImage
import Vision

let source = CIImage(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))!
let context = CIContext(), half = source.extent.width / 2
for i in 0..<4 {
    let x = CGFloat(i % 2) * half, y = i < 2 ? half : 0
    let tile = source.cropped(to: CGRect(x: x, y: y, width: half, height: half))
        .transformed(by: CGAffineTransform(translationX: -x, y: -y))
    let request = VNGenerateForegroundInstanceMaskRequest()
    let handler = VNImageRequestHandler(cgImage: context.createCGImage(tile, from: tile.extent)!)
    try handler.perform([request])
    let result = request.results!.first!
    let cut = try result.generateMaskedImage(ofInstances: result.allInstances, from: handler, croppedToInstancesExtent: false)
    let out = CIImage(cvPixelBuffer: cut)
    try context.writePNGRepresentation(of: out, to: URL(fileURLWithPath: "\(CommandLine.arguments[2])/pal\(i).png"), format: .RGBA8, colorSpace: CGColorSpace(name: CGColorSpace.sRGB)!)
}
