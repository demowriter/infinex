//! Native theme palettes, icons, motion parameters and periodic table.
#[derive(Copy, Clone, Debug)]
pub struct Skin {
    pub primary: u32,
    pub secondary: u32,
    pub rim: [f32; 4],
    pub angle: f32,
    // RGBA followed by the opacity multiplier.
    pub top: [f32; 5],
    pub bottom: [f32; 5],
    // Radius x/y, center x/y (%), RGBA, transparent stop (%).
    pub glows: [[f32; 9]; 2],
}
pub fn svg_source(name: &str) -> &'static str {
    match name {
"actions"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <path d=\"M8.8 1.8L3.5 9h4.3l-.8 5.2L12.5 7H8.2l.6-5.2z\" />\n              </svg>",
"all"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linejoin=\"round\"><rect x=\"2.4\" y=\"2.4\" width=\"4.6\" height=\"4.6\" rx=\"1\"/><rect x=\"9\" y=\"2.4\" width=\"4.6\" height=\"4.6\" rx=\"1\"/><rect x=\"2.4\" y=\"9\" width=\"4.6\" height=\"4.6\" rx=\"1\"/><rect x=\"9\" y=\"9\" width=\"4.6\" height=\"4.6\" rx=\"1\"/></svg>",
"btn-add-snippet"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.7\" stroke-linecap=\"round\"><path d=\"M8 3.2v9.6M3.2 8h9.6\"/></svg>",
"btn-clear-clip"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"hold-ring-svg\" viewBox=\"0 0 16 16\">\n                      <circle cx=\"8\" cy=\"8\" r=\"6\" fill=\"none\" stroke=\"currentColor\" stroke-opacity=\"0.22\" stroke-width=\"1.8\" />\n                      <circle class=\"hold-ring-circle\" cx=\"8\" cy=\"8\" r=\"6\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-dasharray=\"37.7\" stroke-dashoffset=\"37.7\" transform=\"rotate(-90 8 8)\" />\n                    </svg>",
"btn-clear-done-todos"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"hold-ring-svg\" viewBox=\"0 0 16 16\" aria-hidden=\"true\">\n                    <circle cx=\"8\" cy=\"8\" r=\"6\" fill=\"none\" stroke=\"currentColor\" stroke-opacity=\"0.22\" stroke-width=\"1.8\" />\n                    <circle class=\"hold-ring-circle\" cx=\"8\" cy=\"8\" r=\"6\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-dasharray=\"37.7\" stroke-dashoffset=\"37.7\" transform=\"rotate(-90 8 8)\" />\n                  </svg>",
"btn-clear-persona"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\">\n                    <path d=\"M3.2 7.2A4.8 4.8 0 1 1 4.6 11.4\" />\n                    <path d=\"M3.2 3.8v3.4h3.4\" />\n                  </svg>",
"btn-collapse"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <path d=\"M6 4l4 4-4 4\" />\n              </svg>",
"btn-crosshair"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\">\n                        <circle cx=\"8\" cy=\"8\" r=\"4.5\" />\n                        <path d=\"M8 1.5v2.2M8 12.3v2.2M1.5 8h2.2M12.3 8h2.2\" stroke-linecap=\"round\" />\n                        <circle cx=\"8\" cy=\"8\" r=\"1\" fill=\"currentColor\" />\n                      </svg>",
"btn-dock-mode"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <rect x=\"2.5\" y=\"2.5\" width=\"4\" height=\"11\" rx=\"1.5\" />\n                <rect x=\"9.5\" y=\"4.5\" width=\"4\" height=\"7\" rx=\"1.5\" />\n              </svg>",
"btn-edge"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <path d=\"M5 4L2 8l3 4\" />\n                <path d=\"M11 4l3 4-3 4\" />\n                <path d=\"M2 8h12\" />\n              </svg>",
"btn-launch-all"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"currentColor\" aria-hidden=\"true\">\n                        <path d=\"M4.4 3.1a.6.6 0 0 1 .9-.52l7.4 4.4a.6.6 0 0 1 0 1.04l-7.4 4.4a.6.6 0 0 1-.9-.52V3.1Z\"/>\n                      </svg>",
"btn-persona-watermark"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\">\n                    <rect x=\"2.2\" y=\"2.6\" width=\"11.6\" height=\"10.8\" rx=\"2.2\" />\n                    <circle cx=\"6\" cy=\"6.1\" r=\"1.2\" />\n                    <path d=\"M3.4 11.8l2.8-2.9 2.1 2 1.8-1.8 2.5 2.7\" />\n                  </svg>",
"btn-pin"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <path d=\"M9.5 2.5l4 4-1.5 1.5-1-.5-2.5 2.5.5 2-1.5 1.5-2.5-2.5L2.5 13.5l2.5-2.5-2.5-2.5L4 7l2 .5L8.5 5l-.5-1L9.5 2.5z\" />\n              </svg>",
"btn-refresh"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <path d=\"M13.5 8a5.5 5.5 0 1 1-1.35-3.6\" />\n                <path d=\"M13.5 2.5v2.8h-2.8\" />\n              </svg>",
"btn-saved-search"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" style=\"width:12px;height:12px\">\n                        <circle cx=\"7\" cy=\"7\" r=\"4.5\" />\n                        <path d=\"M10.5 10.5L14 14\" stroke-linecap=\"round\" />\n                      </svg>",
"btn-theme"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <path d=\"M12.8 10.2A5.3 5.3 0 0 1 5.8 3.2a5.5 5.5 0 1 0 7 7z\" />\n              </svg>",
"clip-sub-history"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"8\" cy=\"8\" r=\"5.5\"/><path d=\"M8 5v3.2l2.1 1.3\"/></svg>",
"clip-sub-images"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"2.2\" y=\"2.8\" width=\"11.6\" height=\"10.4\" rx=\"1.6\"/><circle cx=\"5.7\" cy=\"6.1\" r=\"1\"/><path d=\"M3.2 11.4l2.8-2.6 2.1 1.9 2.4-2.4 2.3 3.1\"/></svg>",
"clip-sub-snippets"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M4.2 2.8h7.6a1 1 0 0 1 1 1v9.4l-4.8-2.6-4.8 2.6V3.8a1 1 0 0 1 1-1Z\"/></svg>",
"clipboard"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <rect x=\"3.2\" y=\"3\" width=\"9.6\" height=\"11\" rx=\"1.6\" />\n                <path d=\"M6 2.5h4a.8.8 0 0 1 .8.8v.9H5.2v-.9a.8.8 0 0 1 .8-.8z\" />\n                <path d=\"M5.5 7.2h5M5.5 10h3.6\" />\n              </svg>",
"cmd"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"2\" y=\"2.8\" width=\"12\" height=\"10.4\" rx=\"1.6\"/><path d=\"M4.6 6.2 6.8 8l-2.2 1.8M8.2 9.8h3.2\"/></svg>",
"codec"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M5.2 5.2 2.4 8l2.8 2.8M10.8 5.2 13.6 8l-2.8 2.8M9 3.6 7 12.4\"/></svg>",
"folder"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M2.2 4.2a1.2 1.2 0 0 1 1.2-1.2h3l1.2 1.4h5a1.2 1.2 0 0 1 1.2 1.2v6.2a1.2 1.2 0 0 1-1.2 1.2H3.4a1.2 1.2 0 0 1-1.2-1.2V4.2Z\"/></svg>",
"fx-autumn"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 20\" fill=\"none\"><path d=\"M10 2.4 11.5 6l3.2-1.4-1.2 3.4 3.4 1.2-2.8 2.2 1.1 2-3.4-.3-.9 2.3v2.4H9.1v-2.4l-.9-2.3-3.4.3 1.1-2L3.1 9.2l3.4-1.2-1.2-3.4L8.5 6 10 2.4Z\" fill=\"#fb923c\" stroke=\"#f59e0b\" stroke-width=\"0.7\" stroke-linejoin=\"round\"/><path d=\"M10 6.5v8.2\" stroke=\"#fff7ed\" stroke-width=\"0.9\" stroke-linecap=\"round\" opacity=\"0.65\"/></svg>",
"fx-none"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\"><circle cx=\"10\" cy=\"10\" r=\"6.2\"/><path d=\"m5.6 14.4 8.8-8.8\"/></svg>",
"fx-shadow"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 20\" fill=\"none\"><defs><linearGradient id=\"dp-sg-ring\" x1=\"2\" y1=\"3\" x2=\"18\" y2=\"17\" gradientUnits=\"userSpaceOnUse\"><stop offset=\"0%\" stop-color=\"#fda4af\"/><stop offset=\"50%\" stop-color=\"#c084fc\"/><stop offset=\"100%\" stop-color=\"#60a5fa\"/></linearGradient></defs><circle cx=\"10\" cy=\"10\" r=\"6.4\" stroke=\"url(#dp-sg-ring)\" stroke-width=\"1.7\"/><path d=\"M14.2 3.2v3.6M12.4 5h3.6\" stroke=\"#fff\" stroke-width=\"1.35\" stroke-linecap=\"round\"/></svg>",
"fx-spring"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 20\" fill=\"none\"><g fill=\"#f9a8d4\" stroke=\"#f472b6\" stroke-width=\"0.7\"><path d=\"M10 9.6C8.2 6.8 8.3 3.4 10 2.4c1.7 1 1.8 4.4 0 7.2Z\"/><path d=\"M10.4 9.8c2-2.6 5.2-3.5 6.6-2.2-.3 1.9-3.4 3-6.6 2.2Z\"/><path d=\"M10.2 10.3c3 .7 5 3.4 4.3 5.2-1.9.3-4.1-2.1-4.3-5.2Z\"/><path d=\"M9.8 10.3c-.2 3.1-2.4 5.5-4.3 5.2-.7-1.8 1.3-4.5 4.3-5.2Z\"/><path d=\"M9.6 9.8C6.4 10.6 3.3 9.5 3 7.6c1.4-1.3 4.6-.4 6.6 2.2Z\"/></g><circle cx=\"10\" cy=\"10\" r=\"1.5\" fill=\"#fdf2f8\"/></svg>",
"fx-summer"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 20\" fill=\"none\"><circle cx=\"11.2\" cy=\"8.8\" r=\"5\" fill=\"#bef264\" opacity=\"0.22\"/><circle cx=\"11.2\" cy=\"8.8\" r=\"2.2\" fill=\"#bef264\"/><path d=\"M11.2 4.3v1.6M11.2 11.7v1.6M6.7 8.8h1.6M14.1 8.8h1.6\" stroke=\"#fde047\" stroke-width=\"1.2\" stroke-linecap=\"round\"/><circle cx=\"5.5\" cy=\"14\" r=\"1.4\" fill=\"#6ee7b7\" opacity=\"0.9\"/><circle cx=\"15.2\" cy=\"14.6\" r=\"1\" fill=\"#fde047\" opacity=\"0.8\"/></svg>",
"fx-winter"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"#7dd3fc\" stroke-width=\"1.6\" stroke-linecap=\"round\"><path d=\"M10 2.2v15.6M3.25 6.1l13.5 7.8M16.75 6.1l-13.5 7.8\"/><path d=\"M8.1 4.1 10 5.6l1.9-1.5M8.1 15.9 10 14.4l1.9 1.5M4.4 8.5l2.1-.3-.8-2M15.6 11.5l-2.1.3.8 2M14.3 6.2l-.8 2 2.1.3M5.7 13.8l.8-2-2.1-.3\"/></svg>",
"gen"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"2.6\" y=\"2.6\" width=\"10.8\" height=\"10.8\" rx=\"2\"/><circle cx=\"5.8\" cy=\"5.8\" r=\"0.8\" fill=\"currentColor\"/><circle cx=\"10.2\" cy=\"5.8\" r=\"0.8\" fill=\"currentColor\"/><circle cx=\"8\" cy=\"8\" r=\"0.8\" fill=\"currentColor\"/><circle cx=\"5.8\" cy=\"10.2\" r=\"0.8\" fill=\"currentColor\"/><circle cx=\"10.2\" cy=\"10.2\" r=\"0.8\" fill=\"currentColor\"/></svg>",
"grid"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"currentColor\">\n                          <rect x=\"2\" y=\"2\" width=\"5.2\" height=\"5.2\" rx=\"1.2\" />\n                          <rect x=\"8.8\" y=\"2\" width=\"5.2\" height=\"5.2\" rx=\"1.2\" />\n                          <rect x=\"2\" y=\"8.8\" width=\"5.2\" height=\"5.2\" rx=\"1.2\" />\n                          <rect x=\"8.8\" y=\"8.8\" width=\"5.2\" height=\"5.2\" rx=\"1.2\" />\n                        </svg>",
"json"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M5.6 3.2c-1.2 0-1.6.7-1.6 1.7v1.7c0 .8-.5 1.3-1.2 1.4.7.1 1.2.6 1.2 1.4v1.7c0 1 .4 1.7 1.6 1.7M10.4 3.2c1.2 0 1.6.7 1.6 1.7v1.7c0 .8.5 1.3 1.2 1.4-.7.1-1.2.6-1.2 1.4v1.7c0 1-.4 1.7-1.6 1.7\"/></svg>",
"lan"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M3 6h10l-2.5-2.5M13 10H3l2.5 2.5\"/></svg>",
"large"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"currentColor\">\n                          <rect x=\"2\" y=\"2\" width=\"5.2\" height=\"5.2\" rx=\"1.2\" />\n                          <rect x=\"8.8\" y=\"2\" width=\"5.2\" height=\"5.2\" rx=\"1.2\" />\n                          <rect x=\"2\" y=\"8.8\" width=\"5.2\" height=\"5.2\" rx=\"1.2\" />\n                          <rect x=\"8.8\" y=\"8.8\" width=\"5.2\" height=\"5.2\" rx=\"1.2\" />\n                        </svg>",
"list"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\">\n                          <path d=\"M2.5 4h11M2.5 8h11M2.5 12h11\" />\n                        </svg>",
"media"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\"><path d=\"M3 6.5v3M5.5 4.2v7.6M8 2.8v10.4M10.5 4.8v6.4M13 6.5v3\"/></svg>",
"notes"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <rect x=\"3\" y=\"2.2\" width=\"10\" height=\"11.6\" rx=\"1.8\" />\n                <path d=\"M5.4 6h5.2M5.4 8.8h5.2M5.4 11.4h3.1\" />\n              </svg>",
"notes-sub-pad"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M11.2 2.6a1.4 1.4 0 0 1 2 2L6 11.8l-2.8.8.8-2.8 7.2-7.2Z\"/><path d=\"M3.2 13.6h9.6\"/></svg>",
"notes-sub-todo"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"2.4\" y=\"2.4\" width=\"11.2\" height=\"11.2\" rx=\"2\"/><path d=\"M5.2 8.2 7.2 10.2 10.8 6\"/></svg>",
"qr"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"2.4\" y=\"2.4\" width=\"4.4\" height=\"4.4\" rx=\"0.8\"/><rect x=\"9.2\" y=\"2.4\" width=\"4.4\" height=\"4.4\" rx=\"0.8\"/><rect x=\"2.4\" y=\"9.2\" width=\"4.4\" height=\"4.4\" rx=\"0.8\"/><path d=\"M9.2 9.2h1.8v1.8H9.2zM12.2 9.2h1.4M11 12.2h2.6v1.4H9.2\"/></svg>",
"slim-actions"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M9.2 1.8L4 8.8h4l-1.2 5.4 5.2-7H8z\"/></svg>",
"slim-clipboard"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linejoin=\"round\"><rect x=\"3.2\" y=\"3\" width=\"9.6\" height=\"11\" rx=\"1.6\"/><path d=\"M6 2.2h4v1.8H6z\" stroke-linecap=\"round\"/><path d=\"M5.4 7h5.2M5.4 9.6h3.6\" stroke-linecap=\"round\"/></svg>",
"slim-launch_all"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linejoin=\"round\"><polygon points=\"4.5,3 12.5,8 4.5,13\" fill=\"currentColor\" stroke=\"none\"/></svg>",
"slim-notes"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linejoin=\"round\"><path d=\"M3.2 2.6h9.6v7.8L10 13.4H3.2z\"/><path d=\"M10 10.4h2.8M5.5 6h5M5.5 8.5h3.5\" stroke-linecap=\"round\"/></svg>",
"slim-pick"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\"><circle cx=\"8\" cy=\"8\" r=\"4.5\"/><path d=\"M8 1.5v2.2M8 12.3v2.2M1.5 8h2.2M12.3 8h2.2\" stroke-linecap=\"round\"/><circle cx=\"8\" cy=\"8\" r=\"1\" fill=\"currentColor\"/></svg>",
"slim-qr"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><rect x=\"2.4\" y=\"2.4\" width=\"4.4\" height=\"4.4\" rx=\"0.8\"/><rect x=\"9.2\" y=\"2.4\" width=\"4.4\" height=\"4.4\" rx=\"0.8\"/><rect x=\"2.4\" y=\"9.2\" width=\"4.4\" height=\"4.4\" rx=\"0.8\"/><path d=\"M9.2 9.2h1.8v1.8H9.2zM12.2 9.2h1.4M11 12.2h2.6v1.4H9.2\"/></svg>",
"small"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"currentColor\">\n                          <rect x=\"2\" y=\"2\" width=\"3\" height=\"3\" rx=\"0.8\" />\n                          <rect x=\"6.5\" y=\"2\" width=\"3\" height=\"3\" rx=\"0.8\" />\n                          <rect x=\"11\" y=\"2\" width=\"3\" height=\"3\" rx=\"0.8\" />\n                          <rect x=\"2\" y=\"6.5\" width=\"3\" height=\"3\" rx=\"0.8\" />\n                          <rect x=\"6.5\" y=\"6.5\" width=\"3\" height=\"3\" rx=\"0.8\" />\n                          <rect x=\"11\" y=\"6.5\" width=\"3\" height=\"3\" rx=\"0.8\" />\n                          <rect x=\"2\" y=\"11\" width=\"3\" height=\"3\" rx=\"0.8\" />\n                          <rect x=\"6.5\" y=\"11\" width=\"3\" height=\"3\" rx=\"0.8\" />\n                          <rect x=\"11\" y=\"11\" width=\"3\" height=\"3\" rx=\"0.8\" />\n                        </svg>",
"time"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"8\" cy=\"8\" r=\"5.5\"/><path d=\"M8 4.8v3.4l2.3 1.4\"/></svg>",
"tool"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M9.8 3.2a3.3 3.3 0 0 0-3.7 4.9L2.8 11.4a1.2 1.2 0 0 0 1.7 1.7l3.3-3.3a3.3 3.3 0 0 0 4.9-3.7l-1.9 1.9-1.9-1.9 1.9-1.9Z\"/></svg>",
"tools"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n                <path d=\"M5.2 5L2.2 8l3 3M10.8 5l3 3-3 3M9 3.5L7 12.5\" />\n              </svg>",
"url"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><circle cx=\"8\" cy=\"8\" r=\"5.5\"/><path d=\"M2.8 8h10.4M8 2.5c1.6 1.5 2.4 3.4 2.4 5.5S9.6 12 8 13.5C6.4 12 5.6 10.1 5.6 8S6.4 4 8 2.5Z\"/></svg>",
"windows"=>"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.45\" stroke-linejoin=\"round\">\n                <rect x=\"2\" y=\"2.5\" width=\"5.2\" height=\"4.8\" rx=\"1.2\" />\n                <rect x=\"8.8\" y=\"2.5\" width=\"5.2\" height=\"4.8\" rx=\"1.2\" />\n                <rect x=\"2\" y=\"8.8\" width=\"5.2\" height=\"4.7\" rx=\"1.2\" />\n                <rect x=\"8.8\" y=\"8.8\" width=\"5.2\" height=\"4.7\" rx=\"1.2\" />\n              </svg>",
_=>"",}
}
pub const HEADER: f32 = 44.0;
pub const FOOTER: f32 = 38.0;
pub const INSET: f32 = 12.0;
pub const TOP: f32 = 10.0;
pub const BRAND: f32 = 14.0;
pub const HEADER_BTN: f32 = 28.0;
pub const RAIL: f32 = 44.0;
pub const TAB_W: f32 = 36.0;
pub const TAB_H: f32 = 44.0;
pub const TAB_FONT: f32 = 9.5;
pub const TAB_ICON: f32 = 15.0;
pub const TAB_GAP: f32 = 6.0;
pub const RADIUS: f32 = 14.0;
pub const GLASS_RADIUS: f32 = 20.0;
pub const TOOL_W: f32 = 30.0;
pub const TOOL_H: f32 = 24.0;
pub const TOOL_ICON: f32 = 14.0;
pub const CHIP_H: f32 = 22.0;
pub const CHIP_PAD: f32 = 8.0;
pub const PILL_HOVER: f32 = 15.0;
pub const GLOW_H: f32 = 30.0;
pub const GLOW_HOVER: f32 = 40.0;
pub const PILL_W: f32 = 10.0;
pub const PILL_H: f32 = 76.0;
pub const SLIM_ITEM: f32 = 36.0;
pub const SLIM_BTN: f32 = 32.0;
pub const SLIM_BTN_H: f32 = 22.0;
pub const SLIM_ICON: f32 = 22.0;
pub const SLIM_GAP: f32 = 6.0;
pub const SLIM_HANDLE: f32 = 30.0;
pub const GRID_GAP: f32 = 6.0;
pub const SMALL_ICON: f32 = 21.0;
pub const LARGE_ICON: f32 = 28.0;
pub const LIST_ICON: f32 = 18.0;
pub const ROW_ICON: f32 = 24.0;
pub const ROW_FONT: f32 = 12.5;
pub const ROW_SUB: f32 = 10.5;
pub const ROW_GAP: f32 = 5.0;
pub const MARK_DARK: f32 = 0.22;
pub const MARK_LIGHT: f32 = 0.18;
pub const MASK: [(f32, f32); 4] = [(0.0, 0.35), (0.14, 0.92), (0.86, 0.95), (1.0, 0.45)];
pub const DARK_TEXT_PRIMARY: u32 = 0xfafafa;
pub const DARK_TEXT_SECONDARY: u32 = 0xc8c8cd;
pub const DARK_TEXT_MUTED: u32 = 0x8b8b93;
pub const DARK_RUNNING: u32 = 0x34d399;
pub const DARK_TRAY: u32 = 0xfbbf24;
pub const DARK_IDLE: u32 = 0x52525b;
pub const LIGHT_TEXT_PRIMARY: u32 = 0x18181b;
pub const LIGHT_TEXT_SECONDARY: u32 = 0x45454b;
pub const LIGHT_TEXT_MUTED: u32 = 0x6b6b72;
pub const LIGHT_RUNNING: u32 = 0x16a34a;
pub const LIGHT_TRAY: u32 = 0xd97706;
pub const LIGHT_IDLE: u32 = 0xa1a1aa;
pub fn persona(id: &str, liquid: bool, light: bool) -> Option<Skin> {
    Some(match (id, liquid, light) {
        ("claude", false, false) => Skin {
            primary: 0xd97757,
            secondary: 0xf5c29b,
            rim: [217.0, 119.0, 87.0, 0.38],
            angle: 160.0,
            top: [26.0, 17.0, 13.0, 0.91, 0.0],
            bottom: [38.0, 24.0, 17.0, 0.87, 0.0],
            glows: [
                [290.0, 210.0, 82.0, 12.0, 217.0, 119.0, 87.0, 0.22, 68.0],
                [270.0, 220.0, 18.0, 88.0, 245.0, 194.0, 155.0, 0.18, 68.0],
            ],
        },
        ("claude", true, false) => Skin {
            primary: 0xd97757,
            secondary: 0xf5c29b,
            rim: [217.0, 119.0, 87.0, 0.38],
            angle: 155.0,
            top: [30.0, 19.0, 14.0, 0.32, 0.48],
            bottom: [42.0, 26.0, 19.0, 0.3, 0.48],
            glows: [
                [290.0, 210.0, 82.0, 12.0, 217.0, 119.0, 87.0, 0.24, 66.0],
                [270.0, 220.0, 18.0, 88.0, 245.0, 194.0, 155.0, 0.2, 66.0],
            ],
        },
        ("claude", _, true) => Skin {
            primary: 0xd97757,
            secondary: 0xf5c29b,
            rim: [255.0, 255.0, 255.0, 0.88],
            angle: 160.0,
            top: [252.0, 245.0, 238.0, 0.88, 0.0],
            bottom: [245.0, 233.0, 222.0, 0.84, 0.0],
            glows: [
                [290.0, 210.0, 82.0, 12.0, 217.0, 119.0, 87.0, 0.22, 68.0],
                [270.0, 220.0, 18.0, 88.0, 245.0, 194.0, 155.0, 0.26, 68.0],
            ],
        },
        ("deepseek", false, false) => Skin {
            primary: 0x38bdf8,
            secondary: 0x60a5fa,
            rim: [56.0, 189.0, 248.0, 0.38],
            angle: 160.0,
            top: [8.0, 18.0, 34.0, 0.91, 0.0],
            bottom: [13.0, 28.0, 52.0, 0.87, 0.0],
            glows: [
                [300.0, 210.0, 82.0, 10.0, 56.0, 189.0, 248.0, 0.24, 68.0],
                [270.0, 220.0, 18.0, 90.0, 59.0, 130.0, 246.0, 0.22, 68.0],
            ],
        },
        ("deepseek", true, false) => Skin {
            primary: 0x38bdf8,
            secondary: 0x60a5fa,
            rim: [56.0, 189.0, 248.0, 0.38],
            angle: 155.0,
            top: [10.0, 22.0, 42.0, 0.3, 0.48],
            bottom: [15.0, 32.0, 58.0, 0.28, 0.48],
            glows: [
                [300.0, 210.0, 82.0, 10.0, 56.0, 189.0, 248.0, 0.26, 66.0],
                [270.0, 220.0, 18.0, 90.0, 59.0, 130.0, 246.0, 0.24, 66.0],
            ],
        },
        ("deepseek", _, true) => Skin {
            primary: 0x38bdf8,
            secondary: 0x60a5fa,
            rim: [255.0, 255.0, 255.0, 0.88],
            angle: 160.0,
            top: [236.0, 247.0, 255.0, 0.88, 0.0],
            bottom: [218.0, 236.0, 252.0, 0.84, 0.0],
            glows: [
                [300.0, 210.0, 82.0, 10.0, 56.0, 189.0, 248.0, 0.24, 68.0],
                [270.0, 220.0, 18.0, 90.0, 96.0, 165.0, 250.0, 0.22, 68.0],
            ],
        },
        ("doubao", false, false) => Skin {
            primary: 0xf43f5e,
            secondary: 0xe5a95c,
            rim: [244.0, 63.0, 94.0, 0.34],
            angle: 160.0,
            top: [25.0, 17.0, 16.0, 0.9, 0.0],
            bottom: [34.0, 22.0, 21.0, 0.86, 0.0],
            glows: [
                [280.0, 210.0, 84.0, 12.0, 244.0, 63.0, 94.0, 0.2, 68.0],
                [270.0, 220.0, 16.0, 90.0, 229.0, 169.0, 92.0, 0.18, 68.0],
            ],
        },
        ("doubao", true, false) => Skin {
            primary: 0xf43f5e,
            secondary: 0xe5a95c,
            rim: [244.0, 63.0, 94.0, 0.34],
            angle: 155.0,
            top: [28.0, 18.0, 17.0, 0.3, 0.48],
            bottom: [38.0, 24.0, 22.0, 0.28, 0.48],
            glows: [
                [280.0, 210.0, 84.0, 12.0, 244.0, 63.0, 94.0, 0.22, 66.0],
                [270.0, 220.0, 16.0, 90.0, 229.0, 169.0, 92.0, 0.2, 66.0],
            ],
        },
        ("doubao", _, true) => Skin {
            primary: 0xf43f5e,
            secondary: 0xe5a95c,
            rim: [255.0, 255.0, 255.0, 0.88],
            angle: 160.0,
            top: [252.0, 243.0, 242.0, 0.88, 0.0],
            bottom: [245.0, 232.0, 229.0, 0.84, 0.0],
            glows: [
                [280.0, 210.0, 84.0, 12.0, 251.0, 113.0, 133.0, 0.24, 68.0],
                [270.0, 220.0, 16.0, 90.0, 245.0, 194.0, 126.0, 0.22, 68.0],
            ],
        },
        ("gemini-argon", false, false) => Skin {
            primary: 0x7dd3fc,
            secondary: 0xcbd5e1,
            rim: [186.0, 230.0, 253.0, 0.42],
            angle: 160.0,
            top: [16.0, 26.0, 42.0, 0.84, 0.0],
            bottom: [24.0, 35.0, 52.0, 0.78, 0.0],
            glows: [
                [300.0, 220.0, 18.0, 10.0, 186.0, 230.0, 253.0, 0.22, 68.0],
                [260.0, 220.0, 86.0, 84.0, 148.0, 163.0, 184.0, 0.18, 68.0],
            ],
        },
        ("gemini-argon", true, false) => Skin {
            primary: 0x7dd3fc,
            secondary: 0xcbd5e1,
            rim: [186.0, 230.0, 253.0, 0.42],
            angle: 155.0,
            top: [20.0, 34.0, 52.0, 0.22, 0.42],
            bottom: [30.0, 44.0, 66.0, 0.2, 0.44],
            glows: [
                [300.0, 220.0, 18.0, 10.0, 224.0, 242.0, 254.0, 0.24, 66.0],
                [260.0, 220.0, 86.0, 84.0, 125.0, 211.0, 252.0, 0.16, 66.0],
            ],
        },
        ("gemini-argon", _, true) => Skin {
            primary: 0x7dd3fc,
            secondary: 0xcbd5e1,
            rim: [255.0, 255.0, 255.0, 0.88],
            angle: 160.0,
            top: [232.0, 242.0, 252.0, 0.86, 0.0],
            bottom: [214.0, 228.0, 244.0, 0.82, 0.0],
            glows: [
                [300.0, 220.0, 18.0, 10.0, 255.0, 255.0, 255.0, 0.72, 68.0],
                [260.0, 220.0, 86.0, 84.0, 125.0, 211.0, 252.0, 0.26, 68.0],
            ],
        },
        ("gemini-carbon", false, false) => Skin {
            primary: 0xf59e0b,
            secondary: 0xa78bfa,
            rim: [251.0, 191.0, 36.0, 0.34],
            angle: 160.0,
            top: [11.0, 10.0, 16.0, 0.92, 0.0],
            bottom: [18.0, 14.0, 24.0, 0.88, 0.0],
            glows: [
                [280.0, 200.0, 82.0, 12.0, 245.0, 158.0, 11.0, 0.18, 68.0],
                [280.0, 220.0, 16.0, 90.0, 167.0, 139.0, 250.0, 0.18, 68.0],
            ],
        },
        ("gemini-carbon", true, false) => Skin {
            primary: 0xf59e0b,
            secondary: 0xa78bfa,
            rim: [251.0, 191.0, 36.0, 0.34],
            angle: 155.0,
            top: [12.0, 10.0, 18.0, 0.34, 0.48],
            bottom: [20.0, 15.0, 26.0, 0.32, 0.48],
            glows: [
                [280.0, 200.0, 82.0, 12.0, 245.0, 158.0, 11.0, 0.2, 66.0],
                [280.0, 220.0, 16.0, 90.0, 167.0, 139.0, 250.0, 0.2, 66.0],
            ],
        },
        ("gemini-hydrogen", false, false) => Skin {
            primary: 0xc084fc,
            secondary: 0xfcd34d,
            rim: [192.0, 132.0, 252.0, 0.36],
            angle: 160.0,
            top: [18.0, 12.0, 32.0, 0.9, 0.0],
            bottom: [26.0, 16.0, 40.0, 0.85, 0.0],
            glows: [
                [280.0, 210.0, 78.0, 10.0, 252.0, 211.0, 77.0, 0.18, 68.0],
                [280.0, 220.0, 18.0, 88.0, 192.0, 132.0, 252.0, 0.22, 68.0],
            ],
        },
        ("gemini-hydrogen", true, false) => Skin {
            primary: 0xc084fc,
            secondary: 0xfcd34d,
            rim: [192.0, 132.0, 252.0, 0.36],
            angle: 155.0,
            top: [20.0, 14.0, 36.0, 0.28, 0.46],
            bottom: [28.0, 18.0, 44.0, 0.26, 0.48],
            glows: [
                [280.0, 210.0, 78.0, 10.0, 252.0, 211.0, 77.0, 0.2, 66.0],
                [280.0, 220.0, 18.0, 88.0, 192.0, 132.0, 252.0, 0.24, 66.0],
            ],
        },
        ("gemini-neon", false, false) => Skin {
            primary: 0x00e5ff,
            secondary: 0xe879f9,
            rim: [0.0, 229.0, 255.0, 0.34],
            angle: 160.0,
            top: [10.0, 14.0, 30.0, 0.88, 0.0],
            bottom: [14.0, 10.0, 28.0, 0.82, 0.0],
            glows: [
                [280.0, 200.0, 14.0, 8.0, 0.0, 229.0, 255.0, 0.18, 68.0],
                [260.0, 220.0, 90.0, 88.0, 232.0, 121.0, 249.0, 0.2, 68.0],
            ],
        },
        ("gemini-neon", true, false) => Skin {
            primary: 0x00e5ff,
            secondary: 0xe879f9,
            rim: [0.0, 229.0, 255.0, 0.34],
            angle: 155.0,
            top: [12.0, 18.0, 38.0, 0.28, 0.45],
            bottom: [18.0, 12.0, 34.0, 0.26, 0.48],
            glows: [
                [280.0, 200.0, 14.0, 8.0, 0.0, 229.0, 255.0, 0.2, 66.0],
                [260.0, 220.0, 90.0, 88.0, 232.0, 121.0, 249.0, 0.22, 66.0],
            ],
        },
        ("gpt", false, false) => Skin {
            primary: 0xe2e8f0,
            secondary: 0x93c5fd,
            rim: [226.0, 232.0, 240.0, 0.34],
            angle: 160.0,
            top: [14.0, 16.0, 24.0, 0.91, 0.0],
            bottom: [22.0, 25.0, 36.0, 0.87, 0.0],
            glows: [
                [290.0, 210.0, 82.0, 12.0, 226.0, 232.0, 240.0, 0.16, 68.0],
                [270.0, 220.0, 18.0, 88.0, 147.0, 197.0, 253.0, 0.16, 68.0],
            ],
        },
        ("gpt", true, false) => Skin {
            primary: 0xe2e8f0,
            secondary: 0x93c5fd,
            rim: [226.0, 232.0, 240.0, 0.34],
            angle: 155.0,
            top: [16.0, 19.0, 28.0, 0.32, 0.48],
            bottom: [24.0, 28.0, 40.0, 0.3, 0.48],
            glows: [
                [290.0, 210.0, 82.0, 12.0, 226.0, 232.0, 240.0, 0.2, 66.0],
                [270.0, 220.0, 18.0, 88.0, 147.0, 197.0, 253.0, 0.18, 66.0],
            ],
        },
        ("gpt", _, true) => Skin {
            primary: 0xe2e8f0,
            secondary: 0x93c5fd,
            rim: [255.0, 255.0, 255.0, 0.9],
            angle: 160.0,
            top: [240.0, 243.0, 249.0, 0.88, 0.0],
            bottom: [226.0, 232.0, 242.0, 0.84, 0.0],
            glows: [
                [290.0, 210.0, 82.0, 12.0, 255.0, 255.0, 255.0, 0.72, 68.0],
                [270.0, 220.0, 18.0, 88.0, 147.0, 197.0, 253.0, 0.24, 68.0],
            ],
        },
        _ => return None,
    })
}
pub const WINTER_COUNT: usize = 34;
pub const SPRING_COUNT: usize = 22;
pub const SUMMER_COUNT: usize = 20;
pub const AUTUMN_COUNT: usize = 18;
pub const SHADOW_COUNT: usize = 14;
pub const TAIL_SPAN: f32 = 0.17;
pub const SEGMENTS: f32 = 22.0;
pub const ORBIT_IDLE: f32 = 8000.0;
pub const ORBIT_RX: [f32; 2] = [13.8, 9.6];
pub const ORBIT_RY: [f32; 2] = [16.0, 11.4];
pub const ORBIT_TILT: [f32; 2] = [-0.09, -0.04];
pub const ORBIT_SCALE: [f32; 2] = [0.35, 0.25];
pub const ORBIT_STEPS: [f32; 2] = [14.0, 10.0];
pub const ELEMENTS: &[(u8, &str, u8, u8)] = &[
    (1, "H", 1, 1),
    (2, "He", 1, 18),
    (3, "Li", 2, 1),
    (4, "Be", 2, 2),
    (5, "B", 2, 13),
    (6, "C", 2, 14),
    (7, "N", 2, 15),
    (8, "O", 2, 16),
    (9, "F", 2, 17),
    (10, "Ne", 2, 18),
    (11, "Na", 3, 1),
    (12, "Mg", 3, 2),
    (13, "Al", 3, 13),
    (14, "Si", 3, 14),
    (15, "P", 3, 15),
    (16, "S", 3, 16),
    (17, "Cl", 3, 17),
    (18, "Ar", 3, 18),
    (19, "K", 4, 1),
    (20, "Ca", 4, 2),
    (21, "Sc", 4, 3),
    (22, "Ti", 4, 4),
    (23, "V", 4, 5),
    (24, "Cr", 4, 6),
    (25, "Mn", 4, 7),
    (26, "Fe", 4, 8),
    (27, "Co", 4, 9),
    (28, "Ni", 4, 10),
    (29, "Cu", 4, 11),
    (30, "Zn", 4, 12),
    (31, "Ga", 4, 13),
    (32, "Ge", 4, 14),
    (33, "As", 4, 15),
    (34, "Se", 4, 16),
    (35, "Br", 4, 17),
    (36, "Kr", 4, 18),
    (37, "Rb", 5, 1),
    (38, "Sr", 5, 2),
    (39, "Y", 5, 3),
    (40, "Zr", 5, 4),
    (41, "Nb", 5, 5),
    (42, "Mo", 5, 6),
    (43, "Tc", 5, 7),
    (44, "Ru", 5, 8),
    (45, "Rh", 5, 9),
    (46, "Pd", 5, 10),
    (47, "Ag", 5, 11),
    (48, "Cd", 5, 12),
    (49, "In", 5, 13),
    (50, "Sn", 5, 14),
    (51, "Sb", 5, 15),
    (52, "Te", 5, 16),
    (53, "I", 5, 17),
    (54, "Xe", 5, 18),
    (55, "Cs", 6, 1),
    (56, "Ba", 6, 2),
    (57, "La", 6, 3),
    (72, "Hf", 6, 4),
    (73, "Ta", 6, 5),
    (74, "W", 6, 6),
    (75, "Re", 6, 7),
    (76, "Os", 6, 8),
    (77, "Ir", 6, 9),
    (78, "Pt", 6, 10),
    (79, "Au", 6, 11),
    (80, "Hg", 6, 12),
    (81, "Tl", 6, 13),
    (82, "Pb", 6, 14),
    (83, "Bi", 6, 15),
    (84, "Po", 6, 16),
    (85, "At", 6, 17),
    (86, "Rn", 6, 18),
    (87, "Fr", 7, 1),
    (88, "Ra", 7, 2),
    (89, "Ac", 7, 3),
    (104, "Rf", 7, 4),
    (105, "Db", 7, 5),
    (106, "Sg", 7, 6),
    (107, "Bh", 7, 7),
    (108, "Hs", 7, 8),
    (109, "Mt", 7, 9),
    (110, "Ds", 7, 10),
    (111, "Rg", 7, 11),
    (112, "Cn", 7, 12),
    (113, "Nh", 7, 13),
    (114, "Fl", 7, 14),
    (115, "Mc", 7, 15),
    (116, "Lv", 7, 16),
    (117, "Ts", 7, 17),
    (118, "Og", 7, 18),
];
pub const GEMINI: [(&str, u8, &str, &str, &str, u32, u32); 4] = [
    (
        "gemini-hydrogen",
        1,
        "H",
        "GEMINI · HYDROGEN",
        "星宫紫罗兰 × 星耀暖金 · 华丽星殿基调",
        0xc084fc,
        0xfcd34d,
    ),
    (
        "gemini-carbon",
        6,
        "C",
        "GEMINI · CARBON",
        "黑曜丝绒 × 熔金琥珀 × 暮光紫 · 暗夜歌剧基调",
        0xf59e0b,
        0xa78bfa,
    ),
    (
        "gemini-neon",
        10,
        "Ne",
        "GEMINI · NEON",
        "深夜赛博 × 电光青 × 霓虹粉紫 · 元气脉冲基调",
        0x00e5ff,
        0xe879f9,
    ),
    (
        "gemini-argon",
        18,
        "Ar",
        "GEMINI · ARGON",
        "冷冽冰晶 × 冰川蓝 × 钛银 · 未来科研玻璃基调",
        0x7dd3fc,
        0xcbd5e1,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn periodic_coordinates_match_unlocked_personas() {
        let mut positions = std::collections::HashSet::new();
        assert_eq!(ELEMENTS.len(), 90);
        for &(n, _, r, col) in ELEMENTS {
            assert!(positions.insert((r, col)) && n > 0 && r <= 7 && col <= 18);
        }
        for &(id, num, symbol, ..) in &GEMINI {
            assert!(ELEMENTS.iter().any(|v| v.0 == num && v.1 == symbol));
            assert!(persona(id, true, false).is_some())
        }
    }
    #[test]
    fn required_glyphs_have_source_vectors() {
        let modules = crate::dock::PAGES.map(|(k, _)| k);
        let extras = [
            "json",
            "time",
            "codec",
            "gen",
            "media",
            "lan",
            "qr",
            "all",
            "tool",
            "url",
            "folder",
            "cmd",
            "btn-dock-mode",
            "btn-pin",
            "btn-edge",
            "btn-theme",
            "btn-refresh",
            "btn-collapse",
            "btn-crosshair",
            "small",
            "large",
            "grid",
            "list",
            "clip-sub-snippets",
            "clip-sub-history",
            "clip-sub-images",
            "btn-launch-all",
            "notes-sub-todo",
            "notes-sub-pad",
            "btn-saved-search",
            "fx-none",
            "fx-spring",
            "fx-summer",
            "fx-autumn",
            "fx-winter",
            "fx-shadow",
        ];
        for k in modules.into_iter().chain(extras) {
            assert!(svg_source(k).contains("viewBox="), "{k}")
        }
        for (k, _) in crate::dock::QUICK {
            assert!(!svg_source(&format!("slim-{k}")).is_empty(), "{k}")
        }
    }
}
