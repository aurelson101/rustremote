//! User-selected connection files only. Private profile storage remains strict JSON.
use crate::profiles::{
    MAX_PROFILE_BYTES, Platform, ProtocolOptions, RdpSettings, SessionProfile, Workspace,
};
use std::path::Path;

pub enum ImportFile {
    Json(Workspace),
    Rdp(RdpImport),
}

pub struct RdpImport {
    pub username: String,
    pub host: String,
    pub port: u16,
    name: String,
    width: u16,
    height: u16,
    fullscreen: bool,
}

impl ImportFile {
    pub fn decode(path: &Path, bytes: &[u8]) -> Result<Self, String> {
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("rdp"))
        {
            RdpImport::parse(path, bytes).map(Self::Rdp)
        } else {
            Workspace::decode(bytes).map(Self::Json)
        }
    }
}

impl RdpImport {
    fn parse(path: &Path, bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_PROFILE_BYTES {
            return Err("Fichier RDP limité à 2 Mio".into());
        }
        let text = if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
            if !bytes.len().is_multiple_of(2) {
                return Err("UTF-16 incomplet".into());
            }
            let decode = if bytes[0] == 0xff {
                u16::from_le_bytes
            } else {
                u16::from_be_bytes
            };
            char::decode_utf16(bytes[2..].as_chunks::<2>().0.iter().copied().map(decode))
                .collect::<Result<String, _>>()
                .map_err(|_| "UTF-16 invalide")?
        } else {
            std::str::from_utf8(bytes)
                .map_err(|_| "RDP UTF-8 ou UTF-16 avec BOM requis")?
                .trim_start_matches('\u{feff}')
                .to_owned()
        };
        let mut fields = std::collections::HashMap::new();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let mut parts = line.splitn(3, ':');
            let key = parts.next().unwrap_or_default().trim().to_ascii_lowercase();
            // Never copy secrets, command lines, devices, clipboard or trust policies.
            let expected = match key.as_str() {
                "full address"
                | "username"
                | "domain"
                | "gatewayhostname"
                | "loadbalanceinfo"
                | "remoteapplicationprogram"
                | "alternate shell" => "s",
                "server port"
                | "desktopwidth"
                | "desktopheight"
                | "screen mode id"
                | "remoteapplicationmode"
                | "gatewayusagemethod" => "i",
                _ => continue,
            };
            let kind = parts.next().ok_or("Champ RDP incomplet")?;
            let value = parts.next().ok_or("Valeur RDP absente")?.trim();
            if !kind.trim().eq_ignore_ascii_case(expected)
                || value.len() > 512
                || value.chars().any(char::is_control)
                || fields.insert(key, value).is_some()
            {
                return Err("Champ RDP invalide ou dupliqué".into());
            }
        }
        let get = |key: &str| fields.get(key).copied().unwrap_or("");
        if !matches!(get("remoteapplicationmode"), "" | "0")
            || [
                "gatewayhostname",
                "loadbalanceinfo",
                "remoteapplicationprogram",
                "alternate shell",
            ]
            .iter()
            .any(|key| !get(key).is_empty())
            || !matches!(get("gatewayusagemethod"), "" | "0" | "4")
        {
            return Err("Import RDP direct uniquement. Passerelle, RemoteApp ou routage spécial non pris en charge.".into());
        }
        let address = get("full address");
        let (host, explicit) = if let Some(rest) = address.strip_prefix('[') {
            let (host, tail) = rest.split_once(']').ok_or("Adresse IPv6 invalide")?;
            host.parse::<std::net::Ipv6Addr>()
                .map_err(|_| "Adresse IPv6 invalide")?;
            (
                host,
                if tail.is_empty() {
                    None
                } else {
                    Some(tail.strip_prefix(':').ok_or("Port RDP invalide")?)
                },
            )
        } else if address.parse::<std::net::Ipv6Addr>().is_ok() {
            (address, None)
        } else {
            address
                .split_once(':')
                .map_or((address, None), |(h, p)| (h, Some(p)))
        };
        if host.is_empty() {
            return Err("Adresse RDP absente".into());
        }
        let number = |value: &str| value.parse::<u16>().map_err(|_| "Nombre RDP invalide");
        let integer = |key: &str, default| fields.get(key).map_or(Ok(default), |s| number(s));
        let port = integer("server port", 3389)?;
        let explicit = explicit.map(number).transpose()?;
        if fields.contains_key("server port") && explicit.is_some_and(|p| p != port) {
            return Err("Ports RDP contradictoires".into());
        }
        let domain = get("domain");
        let user = get("username");
        let username = if domain.is_empty() {
            user.to_owned()
        } else if let Some((prefix, _)) = user.split_once('\\') {
            if !prefix.eq_ignore_ascii_case(domain) {
                return Err("Domaines RDP contradictoires".into());
            }
            user.to_owned()
        } else {
            format!("{domain}\\{user}")
        };
        let draft = Self {
            name: path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(host)
                .to_owned(),
            host: host.to_owned(),
            port: explicit.unwrap_or(port),
            username,
            width: integer("desktopwidth", 1280)?,
            height: integer("desktopheight", 720)?,
            fullscreen: match integer("screen mode id", 1)? {
                1 => false,
                2 => true,
                _ => return Err("Mode d’affichage RDP invalide".into()),
            },
        };
        // Validate the destination before preview even if the account is supplied later.
        draft.workspace("preview")?;
        Ok(draft)
    }

    pub fn destination(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    pub fn workspace(&self, account: &str) -> Result<Workspace, String> {
        let account = account.trim();
        let (domain, username) = account.split_once('\\').unwrap_or(("", account));
        if username.is_empty() || account.starts_with('\\') || username.contains('\\') {
            return Err(
                "Utilisateur RDP requis, éventuellement sous la forme DOMAINE\\utilisateur".into(),
            );
        }
        let profile = SessionProfile {
            name: self.name.clone(),
            host: self.host.clone(),
            port: self.port,
            username: username.into(),
            credential_ref: None,
            favorite: false,
            folder: String::new(),
            platform: Platform::Windows,
            simulation: false,
            options: ProtocolOptions::Rdp {
                domain: domain.into(),
                width: self.width,
                height: self.height,
                fullscreen: self.fullscreen,
                clipboard: false,
                clipboard_files: false,
                settings: RdpSettings::default(),
            },
        };
        profile.validate()?;
        Ok(Workspace {
            profiles: vec![profile],
            ..Workspace::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_utf16_profile_never_imports_passwords_or_unsafe_options() {
        let rdp = "full address:s:dc05.example.org:3391\r\nusername:s:LAB\\alice\r\ndesktopwidth:i:1920\r\ndesktopheight:i:1080\r\nscreen mode id:i:2\r\npassword 51:b:ABCD\r\nredirectclipboard:i:1\r\nredirectprinters:i:1\r\nauthentication level:i:0\r\nenablecredsspsupport:i:0\r\n";
        let bytes: Vec<_> = "\u{feff}"
            .encode_utf16()
            .chain(rdp.encode_utf16())
            .flat_map(u16::to_le_bytes)
            .collect();
        let ImportFile::Rdp(draft) = ImportFile::decode(Path::new("DC05.RDP"), &bytes).unwrap()
        else {
            panic!()
        };
        let data = draft.workspace(&draft.username).unwrap();
        let p = &data.profiles[0];
        assert_eq!(p.name, "DC05");
        assert_eq!(p.port, 3391);
        assert!(p.credential_ref.is_none());
        let args = p.freerdp_arguments().unwrap();
        for flag in [
            "/d:LAB",
            "/u:alice",
            "/sec:nla",
            "/cert:deny",
            "-clipboard",
            "/size:1920x1080",
            "/f",
        ] {
            assert!(args.iter().any(|a| a == flag));
        }
        assert!(!args.iter().any(|a| a == "/printer"));
        assert!(
            !String::from_utf8(data.export_json().unwrap())
                .unwrap()
                .contains("ABCD")
        );
        assert!(data.merge(&data).is_err());
    }

    #[test]
    fn missing_username_requires_review_and_preserves_ipv6() {
        let draft = RdpImport::parse(
            Path::new("v6.rdp"),
            b"full address:s:[::1]\nserver port:i:3390\n",
        )
        .unwrap();
        assert_eq!(draft.destination(), "[::1]:3390");
        assert!(draft.workspace("").is_err());
        assert_eq!(
            draft.workspace("user@example.org").unwrap().profiles[0].username,
            "user@example.org"
        );
        assert!(Workspace::decode(b"full address:s:localhost").is_err());
        let json = Workspace::default().export_json().unwrap();
        assert!(matches!(
            ImportFile::decode(Path::new("saved.json"), &json),
            Ok(ImportFile::Json(_))
        ));
    }

    #[test]
    fn rejects_conflicting_routes_invalid_addresses_and_oversize_files() {
        let file = Path::new("test.rdp");
        for bad in [
            "full address:s:localhost:0",
            "full address:s:host:3391\nserver port:i:3392",
            "full address:s:host\nFull Address:s:other",
            "full address:s:host\ngatewayhostname:s:gateway",
            "full address:s:host\nremoteapplicationmode:i:1",
            "full address:s:host /extra",
            "full address:s:host\ndesktopwidth:i:65535",
            "username:s:missinghost",
        ] {
            assert!(RdpImport::parse(file, bad.as_bytes()).is_err());
        }
        assert!(RdpImport::parse(file, &[0xff, 0xfe, 0]).is_err());
        assert!(RdpImport::parse(file, &vec![0; MAX_PROFILE_BYTES + 1]).is_err());
    }
}
