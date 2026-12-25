use serde::Serialize;

/// Each key was compared with the page of the project that runs the cache.
pub const KNOWN: [Known; 4] = [
    // https://nix-community.org/cache/
    Known {
        name: "nix-community",
        address: "https://nix-community.cachix.org",
        key: "nix-community.cachix.org-1:mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs=",
    },
    // https://wiki.hypr.land/nix/cachix/
    Known {
        name: "Hyprland",
        address: "https://hyprland.cachix.org",
        key: "hyprland.cachix.org-1:a7pgxzMz7+chwVL3/pzj6jIBMioiJM7ypFP8PwtkuGc=",
    },
    // https://github.com/sodiboo/niri-flake
    Known {
        name: "niri",
        address: "https://niri.cachix.org",
        key: "niri.cachix.org-1:Wv0OmO7PsuocRKzfDoJ3mulSl7Z6oezYhGhR+3W2964=",
    },
    // https://cache.nixos-cuda.org/
    Known {
        name: "CUDA",
        address: "https://cache.nixos-cuda.org",
        key: "cache.nixos-cuda.org:74DUi4Ye579gUqzH4ziL9IyiJBlDpMRn9MBN8oNan9M=",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Known {
    pub name: &'static str,
    pub address: &'static str,
    pub key: &'static str,
}

#[cfg(test)]
mod tests;
