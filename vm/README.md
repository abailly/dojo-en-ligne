# Environment de développement

L'environnement de développement pour le dojo en ligne est basé sur le principe d'un terminal partagé dans Linux. L'utilisation d'un terminal partagé permet de minimiser les coûts de transaction lors des passages de relais durant le dojo, ainsi que les besoins en bande passante réseau. Partager un terminal en lecture/écriture n'étant pas idéal d'un point de vue de la sécurité, il est préférable de le faire dans une machine virtuelle.

Ce répertoire propose deux solutions pour ce faire : une solution hébergée dans les nuages avec [Scaleway](https://console.scaleway.com/), une solution locale avec [Multipass](https://canonical.com/multipass).

Dans les deux cas l'hôte est configuré avec :

* [Emacs](https://emacs.org) de base et [neovim](https://neovim.io) pour l'édition de code,
* Fichiers de configuration ["dotfiles"](./dotfiles)
* [GHCup](https://www.haskell.org/ghcup/) pour du Haskell
* [SBCL](https://www.sbcl.org) avec [Quicklisp](https://www.quicklisp.org/beta/) pour du Common Lisp
* [rustup](https://rustup.rs) pour du Rust
* [nvm](https://github.com/nvm-sh/nvm) pour Javascript/Typescript


# VM Scaleway

Ce répertoire contient du code [opentofu](https://opentofu.org) pour créer une VM Scaleway.

## Initialisation

### Pré-requis

- Installer [OpenTofu](https://opentofu.org)
- Créer des clés d'API dans [Scaleway](https://console.scaleway.com/)
- Les stocker dans un fichier `.scaleway.tfvars` (par exemple):

  ```
  access_key       = "..."
  secret_key       = "..."
  organization_id  = "..."
  project_id       = "..."
  private_key_file = "~/.ssh/private_key_file"
  ```

### Démarrage VM

Initialisation de la configuration OpenTofu:

```
tofu init
```

Démarrage de la VM

```
tofu plan -out plan -var-file .scaleway.tfvars
tofu apply plan
```

Arrêt de la VM

```
tofu destroy -var-file .scaleway.tfvars
```

## Connexion

Pour pouvoir se connecter durant le dojo, ajoutez votre clé publique ssh au fichier [keys](./keys) en faisant une _pull request_, sous la forme:

```
<key-type> <key encoded in base64>
```

Durant la session, les participants peuvent tou·te·s se connecter sur le même terminal dans la VM avec les commandes suivantes (où `x.y.z.t` est l'adresse IP de la VM qui est communiquée avavant le dojo):

```
ssh curry@x.y.z.t
tmux a
```

## Packer

Les fichers [build-env.sh](./build-env.sh) et [build.json]()./build.json) sont utilisés pour construire l'image de la VM avec [packer](https://developer.hashicorp.com/packer)

```bash
packer build -var scw_access_key=123 -var scw_secret_key=345 build.json
```

# Multipass

[multipass](https://canonical.com/multipass) est un outil de gestion de VM Linux/Ubuntu disponible sur tous les systèmes, et constitue une alternative locale à une VM scaleway dans le cloud.

La configuration de la VM est réalisée avec [Cloud Init](https://cloud-init.io) au moyen d'un unique fichier [cloud-init.yaml](./cloud-init.yaml):


```bash
multipass  launch resolute --name spinner --cpus 2 --memory 2G --disk 10G --timeout 1000 --cloud-init cloud-init.yaml
```

## Connexion

[tmate](https://tmate.io) n'offre plus de service de connexion public, il est nécessaire de déployer un serveur.

[upterm](https://github.com/owenthereal/upterm) semble une alternative intéressante, similaire dans son principe. Il est installé sur la machine virtuelle.

Sur la machine hôte:

```
$ upterm host
Session: h6XZADWRx5YK1BaNRIqC

Name:             bash-e8a7
Command:          /bin/bash
Relay:            ssh://uptermd.upterm.dev
Access:           open: anyone with the session ID can join
Guests:           can type; files: primary terminal approval required; forwarding: loopback-approval; shell: shared; exec: approval; approval: terminal

➤ Join:
    upterm join ssh://h6XZADWRx5YK1BaNRIqC@uptermd.upterm.dev
➤ SSH:
    ssh h6XZADWRx5YK1BaNRIqC@uptermd.upterm.dev
➤ SFTP:
    sftp h6XZADWRx5YK1BaNRIqC@uptermd.upterm.dev
➤ SCP:
    scp <local> h6XZADWRx5YK1BaNRIqC@uptermd.upterm.dev:<remote>
    scp h6XZADWRx5YK1BaNRIqC@uptermd.upterm.dev:<remote> <local>
Start the session? [y/n]
```

Les invités peuvent alors se connecter avec

```
ssh h6XZADWRx5YK1BaNRIqC@uptermd.upterm.dev
```

sans avoir besoin de partager leurs clés SSH.

# QEMU

https://docs.cloud-init.io/en/latest/tutorial/qemu.html#launch-a-vm-with-our-user-data

https://cloud-images.ubuntu.com/resolute/current/

```
curl https://cloud-images.ubuntu.com/resolute/current/resolute-server-cloudimg-arm64.img -o resolute-server-cloudimg-arm64.img
```


```
qemu-system-aarch64                                            \
  -M virt \
  -accel hvf \
  -cpu host \
  -smp 2 \
  -m 2g \
    -net nic                                                    \
    -net user                                                   \
    -nographic                                                  \
    -hda resolute-server-cloudimg-arm64.tar,format=raw           \
    -smbios type=1,serial=ds='nocloud;s=http://10.0.2.2:9999/'
```

https://raw.githubusercontent.com/abailly/dojo-en-ligne/refs/heads/main/vm/cloud-init.yaml
