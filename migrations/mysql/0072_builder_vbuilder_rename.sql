-- The page builder's imported-layout metadata was keyed "elementor" and its
-- opaque widget kind was "elementor-widget"; both are now "vbuilder". Cached
-- HTML is redrawn on start (the style marker moved to data-vb-vbuilder="7"),
-- so only the class name of the opaque widget is patched here.
UPDATE builder_layouts SET data = REPLACE(REPLACE(data, '"elementor-widget"', '"vbuilder-widget"'), '"elementor":', '"vbuilder":')
 WHERE data LIKE '%elementor%';
UPDATE builder_layouts SET html = REPLACE(html, 'vb-w-elementor-widget', 'vb-w-vbuilder-widget')
 WHERE html LIKE '%vb-w-elementor-widget%';
UPDATE builder_templates SET data = REPLACE(REPLACE(data, '"elementor-widget"', '"vbuilder-widget"'), '"elementor":', '"vbuilder":')
 WHERE data LIKE '%elementor%';
UPDATE builder_templates SET html = REPLACE(html, 'vb-w-elementor-widget', 'vb-w-vbuilder-widget')
 WHERE html LIKE '%vb-w-elementor-widget%';
UPDATE builder_revisions SET data = REPLACE(REPLACE(data, '"elementor-widget"', '"vbuilder-widget"'), '"elementor":', '"vbuilder":')
 WHERE data LIKE '%elementor%';
