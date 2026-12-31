// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::WindowConfig;

#[test]
fn feature_bounds_and_enums_are_rejected() {
    for bad in [
        "[blocks]\nmax_blocks = 0\n",
        "[blocks]\nmax_blocks = 4097\n",
        "[shell_integration]\nshell_dir = \"bad\\u{1b}\"\n",
        "[search]\nmax_matches = 15\n",
        "[copy_mode]\npage_lines = 201\n",
        "[links]\nallowed_schemes = []\n",
        "[links]\nallowed_schemes = [\"HTTP\"]\n",
        "[links]\nallowed_schemes = [\"http\", \"https\", \"mailto\", \"ftp\", \"ssh\", \"sftp\", \"file\", \"custom\", \"extra\"]\n",
        "[notifications]\nmax_items = 257\n",
        "[restore]\nmax_tabs = 0\n",
        "[panes]\nkeyboard_step = 0.0\n",
        "[panes]\ndivider_hit_px = 33\n",
        "[panes]\nmax_saved_layouts = 65\n",
        "[tabs]\nmax_title_chars = 257\n",
        "[tabs]\nquick_selector_max = 0\n",
        "[profiles]\nmax_profiles = 65\n",
        "[profiles]\nmax_file_bytes = 100\n",
        "[[profiles.entries]]\nname = \"bad name\"\n",
        "[[profiles.entries]]\nname = \"ok\"\nenv_allowlist = [\"API_TOKEN\"]\n",
        "[[profiles.entries]]\nname = \"ok\"\ntheme = \"neon\"\n",
        "[a11y]\nmax_nodes = 0\n",
        "[motion]\nscale_percent = 101\n",
        "[cursor]\nshape = \"triangle\"\n",
        "[cursor]\nstyle = \"spin\"\n",
        "[cursor]\nblink_period_ms = 100\n",
        "[cursor]\nblink_period_ms = 6000\n",
        "[quake]\nwidth_percent = 29\n",
        "[quake]\nheight_percent = 19\n",
        "[broadcast]\nmax_panes = 33\n",
        "[export]\nmax_bytes = 100\n",
        "[ssh_panel]\nhelper = \"bad\\u{1b}\"\n",
        "[ssh_panel]\ntimeout_ms = 99\n",
        "[ssh_panel]\nmax_profiles = 0\n",
        "[ssh_panel]\nmax_output_bytes = 100\n",
        "[plugins]\nmax_surfaces = 0\n",
        "[plugins]\nmax_widgets = 65\n",
        "[plugins]\nsurfaces = [\"bogus\"]\n",
        "[shortcuts]\n[[shortcuts.bindings]]\naction = \"NotAnAction\"\nkeys = \"F2\"\n",
        "[shortcuts]\n[[shortcuts.bindings]]\naction = \"NewTab\"\nkeys = \"Hyper+X\"\n",
        "[gallery]\nmax_skins = 0\n",
        "[unknown_feature]\nenabled = true\n",
        "[links]\nbogus = true\n",
    ] {
        assert!(WindowConfig::parse(bad).is_err(), "should reject: {bad}");
    }
}
