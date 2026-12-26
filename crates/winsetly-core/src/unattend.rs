//! Dynamic `unattend.xml` generation from a profile plus the choices made
//! in the wizard. The password only exists here, in memory, at install
//! time; it is never written to a profile or a log.

use crate::partition::{DiskLayout, PartitionKind, PlannedPartition};
use crate::profile::{Activation, NetworkConfig, Profile, WindowsVersion};

/// Choices that exist only for one installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallChoices {
    pub username: String,
    /// `None` or empty means a blank password; the account then logs on
    /// automatically once and stays passwordless, as the operator chose.
    pub password: Option<String>,
    pub computer_name: String,
    /// Index of the edition inside install.wim/esd.
    pub image_index: u32,
    pub disk_id: u32,
    pub layout: DiskLayout,
    /// Automatic layout to write into the answer file. Empty for manual
    /// mode, where partitioning is done by the agent before Setup runs.
    pub plan: Vec<PlannedPartition>,
    /// Partition number Windows installs to (1-based, after partitioning).
    pub install_partition: u32,
}

pub fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

/// Commands run at first logon: tweaks and licensing the operator owns.
pub fn first_logon_commands(profile: &Profile) -> Vec<String> {
    let mut cmds = Vec::new();
    if profile.tweaks.disable_telemetry {
        cmds.push(
            r#"reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection" /v AllowTelemetry /t REG_DWORD /d 0 /f"#
                .to_string(),
        );
    }
    if profile.tweaks.disable_onedrive_startup {
        cmds.push(
            r#"reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v OneDrive /f"#
                .to_string(),
        );
    }
    if !profile.tweaks.windows_update_enabled {
        cmds.push(
            r#"reg add "HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU" /v NoAutoUpdate /t REG_DWORD /d 1 /f"#
                .to_string(),
        );
    }
    if let Activation::KmsHost { host } = &profile.activation {
        // Point Windows at the operator's own licensed KMS host.
        cmds.push(format!("slmgr.vbs /skms {}", host.trim()));
        cmds.push("slmgr.vbs /ato".to_string());
    }
    cmds
}

fn disk_configuration(choices: &InstallChoices) -> String {
    if choices.plan.is_empty() {
        return String::new();
    }
    let mut partitions = String::new();
    let mut modifications = String::new();
    for (i, part) in choices.plan.iter().enumerate() {
        let order = i + 1;
        let size = match part.size_mib {
            Some(size) => format!("<Size>{size}</Size>"),
            None => "<Extend>true</Extend>".to_string(),
        };
        let type_id = match (choices.layout, part.kind) {
            (DiskLayout::Gpt, PartitionKind::Efi) => {
                "<TypeID>{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}</TypeID>"
            }
            (DiskLayout::Gpt, PartitionKind::Msr) => {
                "<TypeID>{e3c9e316-0b5c-4db8-817d-f92df00215ae}</TypeID>"
            }
            (DiskLayout::Gpt, PartitionKind::Recovery) => {
                "<TypeID>{de94bba4-06d1-4d40-a16a-bfd50179d6ac}</TypeID>"
            }
            _ => "",
        };
        partitions.push_str(&format!(
            "          <CreatePartition wcm:action=\"add\"><Order>{order}</Order>{size}<Type>Primary</Type>{type_id}</CreatePartition>\n"
        ));
        let format = if part.kind == PartitionKind::Msr {
            String::new()
        } else if part.kind == PartitionKind::Efi {
            "<Format>FAT32</Format>".to_string()
        } else {
            "<Format>NTFS</Format>".to_string()
        };
        modifications.push_str(&format!(
            "          <ModifyPartition wcm:action=\"add\"><Order>{order}</Order><PartitionID>{order}</PartitionID>{format}<Label>{}</Label></ModifyPartition>\n",
            escape_xml(&part.label)
        ));
    }
    format!(
        "      <DiskConfiguration>\n        <Disk wcm:action=\"add\">\n          <DiskID>{}</DiskID>\n          <WillWipeDisk>true</WillWipeDisk>\n          <CreatePartitions>\n{partitions}          </CreatePartitions>\n          <ModifyPartitions>\n{modifications}          </ModifyPartitions>\n        </Disk>\n      </DiskConfiguration>\n",
        choices.disk_id
    )
}

fn bypass_commands(profile: &Profile) -> String {
    if profile.windows.version != WindowsVersion::Windows11
        || !profile.tweaks.bypass_windows11_requirements
    {
        return String::new();
    }
    let keys = [
        "BypassTPMCheck",
        "BypassSecureBootCheck",
        "BypassRAMCheck",
        "BypassCPUCheck",
        "BypassStorageCheck",
    ];
    let mut out = String::from("      <RunSynchronous>\n");
    for (i, key) in keys.iter().enumerate() {
        out.push_str(&format!(
            "        <RunSynchronousCommand wcm:action=\"add\"><Order>{}</Order><Path>reg add HKLM\\SYSTEM\\Setup\\LabConfig /v {key} /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>\n",
            i + 1
        ));
    }
    out.push_str("      </RunSynchronous>\n");
    out
}

fn network_component(profile: &Profile) -> String {
    let NetworkConfig::Static {
        ip,
        prefix_len,
        gateway,
        dns,
    } = &profile.network
    else {
        return String::new();
    };
    let dns_entries: String = dns
        .iter()
        .enumerate()
        .map(|(i, server)| {
            format!(
                "            <IpAddress wcm:action=\"add\" wcm:keyValue=\"{}\">{}</IpAddress>\n",
                i + 1,
                escape_xml(server)
            )
        })
        .collect();
    format!(
        "    <component name=\"Microsoft-Windows-TCPIP\" processorArchitecture=\"amd64\" publicKeyToken=\"31bf3856ad364e35\" language=\"neutral\" versionScope=\"nonSxS\">\n      <Interfaces>\n        <Interface wcm:action=\"add\">\n          <Identifier>Ethernet</Identifier>\n          <Ipv4Settings><DhcpEnabled>false</DhcpEnabled></Ipv4Settings>\n          <UnicastIpAddresses>\n            <IpAddress wcm:action=\"add\" wcm:keyValue=\"1\">{ip}/{prefix_len}</IpAddress>\n          </UnicastIpAddresses>\n          <Routes>\n            <Route wcm:action=\"add\"><Identifier>1</Identifier><Prefix>0.0.0.0/0</Prefix><NextHopAddress>{gateway}</NextHopAddress></Route>\n          </Routes>\n        </Interface>\n      </Interfaces>\n    </component>\n    <component name=\"Microsoft-Windows-DNS-Client\" processorArchitecture=\"amd64\" publicKeyToken=\"31bf3856ad364e35\" language=\"neutral\" versionScope=\"nonSxS\">\n      <Interfaces>\n        <Interface wcm:action=\"add\">\n          <Identifier>Ethernet</Identifier>\n          <DNSServerSearchOrder>\n{dns_entries}          </DNSServerSearchOrder>\n        </Interface>\n      </Interfaces>\n    </component>\n"
    )
}

/// Build the full answer file.
pub fn generate(profile: &Profile, choices: &InstallChoices) -> String {
    let password = choices.password.clone().unwrap_or_default();
    let blank_password = password.is_empty();
    let group = if profile.user.is_admin {
        "Administrators"
    } else {
        "Users"
    };
    let keyboards = profile.locale.keyboards.join(";");
    let first_logon: String = first_logon_commands(profile)
        .iter()
        .enumerate()
        .map(|(i, cmd)| {
            format!(
                "        <SynchronousCommand wcm:action=\"add\"><Order>{}</Order><CommandLine>cmd /c {}</CommandLine></SynchronousCommand>\n",
                i + 1,
                escape_xml(cmd)
            )
        })
        .collect();
    let autologon = if blank_password {
        format!(
            "      <AutoLogon><Enabled>true</Enabled><Username>{}</Username><LogonCount>1</LogonCount></AutoLogon>\n",
            escape_xml(&choices.username)
        )
    } else {
        String::new()
    };

    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
  <settings pass="windowsPE">
    <component name="Microsoft-Windows-International-Core-WinPE" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <SetupUILanguage><UILanguage>{ui}</UILanguage></SetupUILanguage>
      <InputLocale>{keyboards}</InputLocale>
      <SystemLocale>{locale}</SystemLocale>
      <UILanguage>{ui}</UILanguage>
      <UserLocale>{locale}</UserLocale>
    </component>
    <component name="Microsoft-Windows-Setup" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
{disk}      <ImageInstall>
        <OSImage>
          <InstallFrom><MetaData wcm:action="add"><Key>/IMAGE/INDEX</Key><Value>{index}</Value></MetaData></InstallFrom>
          <InstallTo><DiskID>{disk_id}</DiskID><PartitionID>{partition}</PartitionID></InstallTo>
        </OSImage>
      </ImageInstall>
      <UserData><AcceptEula>true</AcceptEula></UserData>
{bypass}    </component>
  </settings>
  <settings pass="specialize">
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <ComputerName>{computer}</ComputerName>
      <TimeZone>{timezone}</TimeZone>
    </component>
{network}  </settings>
  <settings pass="oobeSystem">
    <component name="Microsoft-Windows-International-Core" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <InputLocale>{keyboards}</InputLocale>
      <SystemLocale>{locale}</SystemLocale>
      <UILanguage>{ui}</UILanguage>
      <UserLocale>{locale}</UserLocale>
    </component>
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <OOBE>
        <HideEULAPage>true</HideEULAPage>
        <HideLocalAccountScreen>true</HideLocalAccountScreen>
        <HideOEMRegistrationScreen>true</HideOEMRegistrationScreen>
        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
        <ProtectYourPC>3</ProtectYourPC>
      </OOBE>
{autologon}      <UserAccounts>
        <LocalAccounts>
          <LocalAccount wcm:action="add">
            <Name>{username}</Name>
            <DisplayName>{username}</DisplayName>
            <Group>{group}</Group>
            <Password><Value>{password}</Value><PlainText>true</PlainText></Password>
          </LocalAccount>
        </LocalAccounts>
      </UserAccounts>
      <FirstLogonCommands>
{first_logon}      </FirstLogonCommands>
    </component>
  </settings>
</unattend>
"#,
        ui = escape_xml(&profile.locale.ui_language),
        locale = escape_xml(&profile.locale.system_locale),
        keyboards = escape_xml(&keyboards),
        disk = disk_configuration(choices),
        index = choices.image_index,
        disk_id = choices.disk_id,
        partition = choices.install_partition,
        bypass = bypass_commands(profile),
        computer = escape_xml(&choices.computer_name),
        timezone = escape_xml(&profile.locale.time_zone),
        network = network_component(profile),
        autologon = autologon,
        username = escape_xml(&choices.username),
        group = group,
        password = escape_xml(&password),
        first_logon = first_logon,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::partition::default_plan;

    fn choices(password: Option<&str>) -> InstallChoices {
        InstallChoices {
            username: "Admin".into(),
            password: password.map(str::to_string),
            computer_name: "LAB-123456".into(),
            image_index: 6,
            disk_id: 0,
            layout: DiskLayout::Gpt,
            plan: default_plan(DiskLayout::Gpt, 500 * 1024).unwrap(),
            install_partition: 3,
        }
    }

    #[test]
    fn generates_core_sections() {
        let profile = Profile::new_default("office", "Office");
        let xml = generate(&profile, &choices(None));
        assert!(xml.contains("<ComputerName>LAB-123456</ComputerName>"));
        assert!(xml.contains("<TimeZone>Iran Standard Time</TimeZone>"));
        assert!(xml.contains("0409:00000409;0429:00000429"));
        assert!(xml.contains("<WillWipeDisk>true</WillWipeDisk>"));
        assert!(xml.contains("<Value>6</Value>"));
        assert!(xml.contains("BypassTPMCheck"));
    }

    #[test]
    fn blank_password_enables_single_autologon() {
        let profile = Profile::new_default("office", "Office");
        let xml = generate(&profile, &choices(None));
        assert!(xml.contains("<AutoLogon>"));
        let xml = generate(&profile, &choices(Some("s3cret")));
        assert!(!xml.contains("<AutoLogon>"));
        assert!(xml.contains("<Value>s3cret</Value>"));
    }

    #[test]
    fn xml_is_escaped() {
        assert_eq!(escape_xml(r#"a<b>&"c""#), "a&lt;b&gt;&amp;&quot;c&quot;");
        let profile = Profile::new_default("office", "Office");
        let mut c = choices(Some("p<>&"));
        c.username = "A&B".into();
        let xml = generate(&profile, &c);
        assert!(xml.contains("A&amp;B"));
        assert!(xml.contains("p&lt;&gt;&amp;"));
    }

    #[test]
    fn manual_mode_writes_no_disk_configuration() {
        let profile = Profile::new_default("office", "Office");
        let mut c = choices(None);
        c.plan = Vec::new();
        let xml = generate(&profile, &c);
        assert!(!xml.contains("DiskConfiguration"));
    }

    #[test]
    fn no_bypass_for_windows10() {
        let mut profile = Profile::new_default("office", "Office");
        profile.windows.version = WindowsVersion::Windows10;
        let xml = generate(&profile, &choices(None));
        assert!(!xml.contains("LabConfig"));
    }

    #[test]
    fn kms_host_becomes_first_logon_command() {
        let mut profile = Profile::new_default("office", "Office");
        profile.activation = Activation::KmsHost {
            host: "kms.example.local".into(),
        };
        let cmds = first_logon_commands(&profile);
        assert!(cmds.iter().any(|c| c.contains("/skms kms.example.local")));
    }
}
