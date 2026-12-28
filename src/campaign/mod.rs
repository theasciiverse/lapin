
use {
    anyhow::Result,
    crate::{
        app::{
            NewCampaignCommand,
            PackCampaignCommand,
        },
        files,
        persist::{
            self,
            Bag,
            SerdeFormat,
        },
    },
};

mod campaign;
mod loaded_campaign;

pub use {
    campaign::Campaign,
    loaded_campaign::*,
};

pub fn create(ncc: &NewCampaignCommand) -> Result<()> {
    let mut c = Campaign::default();
    c.name = "Unnamed Campaign".to_string();
    let bag = Bag::from(c);
    let format = ncc.output_format.as_ref()
        .and_then(|key| SerdeFormat::from_key(&key))
        .unwrap_or(SerdeFormat::Json);
    let path = persist::write_file(
        &bag,
        &files::level_path(&ncc.path),
        Some(format),
        true,
    )?;
    println!("Campaign written in {}", path.display());
    Ok(())
}

/// write a bag containing a campaign and its levels
/// (which are found preferably in external files and
/// in the initial bag if not found externally)
pub fn pack(pcc: &PackCampaignCommand) -> Result<()> {
    let unpacked_path = files::level_path(&pcc.unpacked_path);
    let in_bag: Bag = persist::read_file(&unpacked_path)?;
    if !in_bag.is_campaign() {
        Err(anyhow!("no campaign found in bag"))?
    }
    let loaded_campaign = LoadedCampaign::load(
        &unpacked_path,
        in_bag,
        LoadOrigin::External,
    )?;
    let mut out_bag = Bag::from(loaded_campaign.campaign.clone());
    let len = loaded_campaign.campaign.levels.len();
    for i in 0..len {
        out_bag.levels.insert(
            loaded_campaign.campaign.levels[i].to_string(),
            loaded_campaign.levels[i].level.clone(),
        );
    }
    let path = persist::write_file(
        &out_bag,
        &files::level_path(&pcc.packed_path),
        None,
        false,
    )?;
    println!("Campaign written in {}", path.display());
    Ok(())
}
