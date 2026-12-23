"""Where each picture of the Placket demo comes from: the Unsplash photo, the
backdrop, how the model stands in the frame, and new colors for a garment."""
import json, os

# name: photo id, filled from picks.json next to this file
IDS = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'picks.json')))
WARM, STONE, COOL, SAND, ROSE = '#e3dbd1', '#d8d3cc', '#d3d6d5', '#dfd2c2', '#e2d2ca'
# picture: (cut-out, backdrop, height of the figure in the frame, sideways shift, 'floor' or 'crop')
# 'crop' runs out of the frame at the bottom: the photo itself ends there
PICTURES = {
    'camel-coat': ('c92', WARM, .9, 0, 'floor'), 'camel-coat-2': ('c95', STONE, .95, 0, 'crop'), 'camel-coat-3': ('c94', WARM, .9, 0, 'floor'),
    'wrap-coat': ('d49', SAND, .93, 0, 'crop'), 'long-coat': ('c91', STONE, .9, 0, 'floor'), 'belted-trench': ('c100', COOL, .9, 0, 'floor'),
    'olive-knit-dress': ('c93', STONE, .92, 0, 'floor'), 'ivory-suit': ('b38', WARM, .97, 0, 'crop'),
    'soft-blazer': ('a38', SAND, .9, 0, 'crop'), 'soft-blazer-2': ('a34', WARM, .92, 0, 'crop'), 'boxy-blazer': ('c48', COOL, .88, 0, 'floor'), 'boxy-blazer-2': ('c49', COOL, .88, 0, 'floor'),
    'velvet-blazer': ('b17', STONE, .9, 0, 'floor'), 'cable-knit': ('b22', WARM, .92, 0, 'crop'), 'mohair-tee': ('b19', ROSE, .9, 0, 'floor'), 'mohair-tee-2': ('a15', ROSE, .9, 0, 'floor'),
    'knit-polo': ('d38', SAND, .93, 0, 'crop'), 'fine-knit': ('c25', STONE, .93, 0, 'crop'), 'fine-knit-2': ('c15', STONE, .88, 0, 'floor'),
    'poplin-shirt': ('b43', STONE, .9, 0, 'floor'), 'satin-shirt': ('b46', SAND, .92, 0, 'crop'), 'satin-shirt-2': ('b48', SAND, .9, 0, 'floor'), 'weekend-shirt': ('c84', COOL, .9, 0, 'floor'), 'denim-shirt': ('c79', COOL, .9, 0, 'floor'),
    'linen-kaftan': ('b58', WARM, .9, 0, 'floor'), 'linen-kaftan-2': ('b67', WARM, .9, 0, 'floor'), 'shirt-dress': ('b54', ROSE, 1.03, 0, 'crop'), 'smock-dress': ('b55', SAND, 1.03, 0, 'crop'),
    'swing-dress': ('b62', STONE, .9, 0, 'floor'), 'swing-dress-2': ('b65', STONE, .88, 0, 'floor'), 'rib-dress': ('c7', COOL, .92, 0, 'crop'), 'slip-dress': ('c11', STONE, .95, 0, 'crop'), 'satin-column': ('c61', COOL, .92, 0, 'crop'), 'satin-column-2': ('c73', COOL, .92, 0, 'crop'),
    'draped-dress': ('c72', ROSE, .92, 0, 'crop'), 'tee-dress': ('b60', COOL, .88, 0, 'floor'),
    'wide-trousers': ('c42', STONE, .91, 0, 'floor'), 'wide-trousers-2': ('a17', STONE, .9, 0, 'floor'), 'pleated-trousers': ('b39', ROSE, .88, 0, 'floor'), 'flared-trousers': ('b52', WARM, .9, 0, 'floor'), 'kick-flares': ('c31', WARM, .88, 0, 'floor'), 'kick-flares-2': ('c34', WARM, .92, 0, 'crop'),
    'striped-skirt': ('c17', SAND, .88, 0, 'floor'), 'striped-skirt-2': ('c18', SAND, .9, 0, 'floor'), 'knit-skirt': ('a23', WARM, .9, 0, 'floor'), 'straight-jeans': ('c75', COOL, .9, 0, 'floor'), 'relaxed-jeans': ('c82', STONE, .9, 0, 'floor'), 'wool-suit': ('c50', COOL, .9, 0, 'floor'), 'peach-suit': ('a18', ROSE, .9, 0, 'floor'),
}
# new colors: name -> (picture, how to find the garment, {color: value})
DYE = {
    'swing-dress': ('green', {'cobalt': '#2747a8', 'wine': '#7c1d33'}),
    'tee-dress': ('white', {'sand': '#dcc6a4', 'sky': '#b3cce0'}),
    'poplin-shirt': ('white', {'sky': '#aecbe6', 'rose': '#ecc4c1'}),
    'smock-dress': ('whole', {'clay': '#c98a68', 'sage': '#a9b594'}),
}
# models photographed in front of a strong color: the hue (0-255) that spills into the hair
SPILL = {**dict.fromkeys(('b56', 'b57', 'b62', 'b65'), (18, 40)), **dict.fromkeys(('c15', 'c17', 'c18', 'c25'), (168, 215)), 'a18': (245, 255)}
