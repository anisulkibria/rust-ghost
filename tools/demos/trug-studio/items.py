"""Where each photographed product comes from: the Unsplash photo, how big it
stands in the square, which part of the cut-out is used (as fractions), and a
point inside the one piece to keep."""
ITEMS = {
    'tomatoes': ('1607305387299-a3d9611cd469', .7), 'eggplant': ('1615484477201-9f4953340fab', .8), 'asparagus': ('1595855759920-86582396756a', .82), 'lemons': ('1587486937303-32eaa2134b78', .74), 'kiwis': ('1585059895524-72359e06133a', .78),
    'mushrooms': ('1504545102780-26774c1bb073', .74, (.4, .58, 1, 1)), 'croissants': ('1623334044303-241021148842', .72, (.28, .245, .76, .8), (.55, .5)), 'free-range-eggs': ('1506976785307-8732e854ad03', .8, (.125, .14, .885, .865)),
    'sweet-peppers-red': ('1563565375-f3fdfdbefa83', .68, (.47, 0, 1, .52), (.3, .6)), 'sweet-peppers-orange': ('1563565375-f3fdfdbefa83', .68, (0, 0, .52, .5), (.3, .5)),
    'sweet-peppers-yellow': ('1563565375-f3fdfdbefa83', .68, (0, .505, .52, 1), (.3, .5)), 'sweet-peppers-green': ('1563565375-f3fdfdbefa83', .68, (.5, .47, 1, 1), (.3, .6)),
    'peaches': ('1629828874514-c1e5103f2150', .8, 'peaches'),
    'broccoli': ('1459411621453-7b03977f4bfc', .74), 'cauliflower': ('1510627498534-cf7e9002facc', .8),
    'carrots': ('1589927986089-35812388d1f4', .86), 'beets': ('1506807803488-8eafc15316c7', .78), 'onions': ('1587049633312-d628ae50a8ae', .76),
    'cucumbers': ('1587411768638-ec71f8e33b78', .78), 'butterhead-lettuce': ('1556801712-76c8eb07bbc9', .78), 'spinach': ('1576045057995-568f588f82fb', .82),
   
    'bananas': ('1571771894821-ce9b6c11b08e', .8), 'pink-apples': ('1568702846914-96b305d2aaeb', .64), 'oranges': ('1587735243615-c03f25aaff15', .64),
    'avocados': ('1601039641847-7857b994d704', .84), 'strawberries': ('1518635017498-87f514b751ba', .74), 'blueberries': ('1498557850523-fd3d118b962e', .76),
    'black-grapes': ('1596363505729-4190a9506133', .86), 'cherries': ('1559181567-c3190ca9959b', .72), 'pineapple': ('1550258987-190a2d41a8ba', .88),
    'mango': ('1553279768-865429fa0078', .72), 'pears': ('1615484477778-ca3b77940c25', .8),
    'watermelon': ('1587049352846-4a222e784d38', .82),
    'country-loaf': ('1586444248902-2f64eddc13df', .82), 'sliced-rye': ('1549931319-a545dcf3bc73', .84),
    'blueberry-muffins': ('1607958996333-41aef7caefaa', .84), 'chocolate-cookies': ('1558961363-fa8fdf82db35', .8), 'chocolate-cake': ('1578985545062-69928b1d9587', .8),
    'glazed-donuts': ('1551106652-a5bcf4b29ab6', .8), 'butter': ('1589985270826-4b7bb135bc9d', .84),
    'farmhouse-cheese': ('1486297678162-eb2a19b0a32d', .8), 'blue-cheese': ('1452195100486-9cc805987862', .8), 'greek-yogurt': ('1571212515416-fef01fc43637', .78),
    'salmon-fillet': ('1599084993091-1cb5c0721cc6', .72), 'ribeye-steaks': ('1603048297172-c92544798d5a', .78), 'whole-chicken': ('1587593810167-a84920ea0781', .84),
    'wildflower-honey': ('1587049352851-8d4e89133924', .86), 'olive-oil': ('1474979266404-7eaacbcd87c5', .88),
    'rigatoni': ('1551462147-37885acc36f1', .78), 'dark-chocolate': ('1606312619070-d48b4c652a52', .82), 'orange-juice': ('1600271886742-f049cd451bba', .88),
    'garden-bowl': ('1512621776951-a57141f2eefd', .8), 'salmon-bowl': ('1546069901-ba9599a7e63c', .8), 'crunchy-kale-salad': ('1540189549336-e6e99c3679fe', .8),
}
PACKS = {'whole-milk': .88, 'oat-drink': .88, 'cold-brew': .84, 'sparkling-lemon': .84, 'strawberry-jam': .74, 'tomato-sauce': .82, 'house-coffee': .82, 'granola': .82, 'basmati-rice': .82}
