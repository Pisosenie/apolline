#!/usr/bin/env bash
# Apolline on Arch from nothing but a user with sudo:
#   curl -fsSL https://raw.githubusercontent.com/Pisosenie/apolline/main/install.sh | bash
# The latest release comes prebuilt and signed from Apolline's own pacman repository.
# APOLLINE_FROM=git builds the newest commit instead; APOLLINE_BUILD=1 builds the release here.
# APOLLINE_GREETER=keep leaves the display manager you have; otherwise greetd shows apolline greet.
# APOLLINE_LIVE=no skips apolline-wall, which draws live wallpapers: videos, shaders, Wallpaper Engine.
# APOLLINE_UPDATE=1 only builds the installed packages again and restarts the shell: apolline update.
set -euo pipefail

# All in a function, so a download cut short runs nothing at all.
main() {

from=${APOLLINE_FROM:-release}
build_here=${APOLLINE_BUILD:-0}
greeter=${APOLLINE_GREETER:-apolline}
live=${APOLLINE_LIVE:-yes}
update=${APOLLINE_UPDATE:-0}
checks=
work=${APOLLINE_WORK:-$HOME/.cache/apolline-install}

say() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
die() { printf '\033[1;31m==>\033[0m %s\n' "$*" >&2; exit 1; }

[[ -f /etc/arch-release ]] || die "this is for Arch Linux"
[[ $EUID -ne 0 ]] || die "run it as your user, it asks for sudo when it needs it"
command -v sudo >/dev/null || die "install sudo and add yourself to it first"

repo=https://github.com/Pisosenie/apolline/releases/download/pacman
# The key that signs the repository. It's checked against this line, not against a file
# downloaded from the same place as the key.
fingerprint=C257B51604A880095AF3626F28C581436C5DA241

has_repo() { grep -qx '\[apolline\]' /etc/pacman.conf; }

add_repo() {
  if ! sudo pacman-key --list-keys "$fingerprint" >/dev/null 2>&1; then
    say "Trusting the key that signs Apolline's packages"
    local key
    key=$(mktemp)
    curl -fsSL "$repo/apolline.gpg" -o "$key"
    local got
    got=$(gpg --show-keys --with-colons "$key" 2>/dev/null | awk -F: '/^fpr/ { print $10; exit }')
    [[ $got == "$fingerprint" ]] || die "the downloaded key is $got, not $fingerprint: stopped"
    sudo pacman-key --add "$key" >/dev/null
    sudo pacman-key --lsign-key "$fingerprint" >/dev/null
    rm -f "$key"
  fi
  if ! has_repo; then
    say "Adding Apolline's repository to /etc/pacman.conf"
    printf '\n[apolline]\nServer = %s\n' "$repo" | sudo tee -a /etc/pacman.conf >/dev/null
  fi
}

prebuilt=0
[[ $from != git && $build_here != 1 ]] && prebuilt=1

if [[ $update != 1 && $prebuilt == 0 ]]; then
  say "Tools to build with"
  sudo pacman -Syu --needed --noconfirm base-devel git
fi

mkdir -p "$work"
fetch() {
  if [[ -d $work/$1/.git ]]; then
    # The installer's own clone: makepkg changes files in it, which a pull would refuse.
    git -C "$work/$1" fetch -q origin
    git -C "$work/$1" reset -q --hard FETCH_HEAD
  else
    git clone -q "https://github.com/Pisosenie/$1" "$work/$1"
  fi
}

build() {
  say "Building $(basename "$1")"
  # Tests inside a running session would see its niri, so they get none.
  (cd "$1" && env -u NIRI_SOCKET -u WAYLAND_DISPLAY makepkg -si --needed --noconfirm $checks "${@:2}")
}

# Installed under exactly that name: pacman -Q also answers for a package that only provides it,
# as apolline-git provides apolline.
installed() { pacman -Qq "$1" 2>/dev/null | grep -qx "$1"; }

# A -git package built from the commit its clone now has, r352.9548436 against 9548436…, or a
# release package at the version its PKGBUILD names: nothing to build.
current() {
  local name=$1 repo=$2 have
  have=$(pacman -Q "$name" 2>/dev/null | awk '{print $2}') || return 1
  if [[ $name == *-git ]]; then
    have=${have#r*.}
    have=${have%%-*}
    [[ -n $have && $(git -C "$work/$repo" rev-parse HEAD) == "$have"* ]]
  else
    [[ ${have%-*} == "$(sed -n 's/^pkgver=//p' "$work/$repo/packaging/arch/$name/PKGBUILD")" ]]
  fi
}

# The release and the git package conflict, and makepkg can't answer that question itself. The new
# one is built first and the old one goes only then, so a failed build leaves a working desktop.
swap() {
  local dir=$1 old=$2
  if ! installed "$old"; then
    build "$dir"
    return
  fi
  say "Building $(basename "$dir") to replace $old"
  (cd "$dir" && env -u NIRI_SOCKET -u WAYLAND_DISPLAY makepkg -sf --noconfirm $checks)
  local built
  mapfile -t built < <(cd "$dir" && makepkg --packagelist)
  sudo pacman -Rdd --noconfirm "$old"
  sudo pacman -U --noconfirm "${built[@]}"
}

restart() {
  [[ -n ${NIRI_SOCKET:-} ]] || return 0
  say "Starting the new shell"
  pkill -x apolline || true
  for _ in $(seq 25); do pgrep -x apolline >/dev/null || break; sleep 0.2; done
  niri msg action spawn -- apolline
}

# Installed from the repository, an update is pacman's: on Arch that's the whole system, since
# the packages are built against today's libraries.
if [[ $update == 1 && $from != git ]] && has_repo; then
  before=$(pacman -Q apolline 2>/dev/null || true)
  sudo pacman -Syu
  [[ $(pacman -Q apolline 2>/dev/null || true) != "$before" ]] && restart
  say "Up to date."
  return
fi

# Built here, an update builds what's installed again and leaves the rest of the system alone.
if [[ $update == 1 ]]; then
  # CI ran the tests on what's published; building them again here doubles the wait.
  checks=--nocheck
  rebuilt=0
  fetch apolline
  if [[ $from == git ]]; then
    if current apolline-git apolline; then
      say "Apolline is up to date"
    else
      swap "$work/apolline/packaging/arch/apolline-git" apolline
      rebuilt=1
    fi
  elif current apolline apolline; then
    say "Apolline is up to date"
  else
    swap "$work/apolline/packaging/arch/apolline" apolline-git
    rebuilt=1
  fi
  if installed apolline-wall-git; then
    fetch apolline-wall
    if current apolline-wall-git apolline-wall; then
      say "apolline-wall is up to date"
    else
      build "$work/apolline-wall/packaging/arch"
    fi
  fi
  [[ $rebuilt == 1 ]] && restart
  say "Up to date."
  return
fi

if [[ $prebuilt == 1 ]]; then
  add_repo
  packages=(apolline apolline-desktop vif-bin)
  [[ $live != no ]] && packages+=(apolline-wall-git)
  say "Installing ${packages[*]}"
  # --ask=4 says yes when pacman offers to swap out a conflicting package, apolline-git for one.
  sudo pacman -Syu --needed --noconfirm --ask=4 "${packages[@]}"
else
  fetch vif
  build "$work/vif/packaging/arch/vif-bin"

  fetch apolline
  if [[ $from == git ]]; then
    swap "$work/apolline/packaging/arch/apolline-git" apolline
  else
    swap "$work/apolline/packaging/arch/apolline" apolline-git
  fi
  build "$work/apolline/packaging/arch/apolline-desktop"

  if [[ $live != no ]]; then
    fetch apolline-wall
    build "$work/apolline-wall/packaging/arch"
  fi
fi

say "Services"
# Quick settings talk to NetworkManager, but a network someone already set up is left alone.
other=""
for manager in iwd systemd-networkd connman; do
  systemctl is-enabled -q "$manager.service" 2>/dev/null && other=$manager
done
if systemctl is-enabled -q NetworkManager.service 2>/dev/null || [[ -z $other ]]; then
  sudo systemctl enable NetworkManager.service
else
  say "Your network stays with $other; Wi-Fi in quick settings needs NetworkManager"
fi
sudo systemctl enable bluetooth.service
systemctl --user enable pipewire.socket pipewire-pulse.socket wireplumber.service 2>/dev/null || true

if [[ $greeter != keep ]]; then
  current=$(readlink /etc/systemd/system/display-manager.service 2>/dev/null || true)
  if [[ -n $current && $current != *greetd* ]]; then
    say "Replacing $(basename "$current") with greetd and apolline greet"
    sudo systemctl disable "$(basename "$current")"
  fi
  if [[ -f /etc/greetd/config.toml ]] && ! cmp -s /usr/share/apolline/greetd.toml /etc/greetd/config.toml; then
    # An earlier copy is never written over: it may be the only one of the first config.
    kept=/etc/greetd/config.toml.before-apolline
    [[ -e $kept ]] && kept=$kept-$(date +%Y%m%d-%H%M%S)
    say "Keeping your greetd config as $kept"
    sudo cp /etc/greetd/config.toml "$kept"
  fi
  sudo install -Dm644 /usr/share/apolline/greetd.toml /etc/greetd/config.toml
  sudo systemctl enable greetd.service
fi

say "Your folders and default apps"
xdg-user-dirs-update
# Only where nothing opens folders yet.
if [[ -z $(xdg-mime query default inode/directory 2>/dev/null) ]]; then
  xdg-mime default com.system76.CosmicFiles.desktop inode/directory
fi

say "Apolline in your niri config"
apolline setup

say "Done. Reboot, log in to niri, and apolline doctor shows what works."
}

main "$@"
