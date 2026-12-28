
use {
    anyhow::Result,
    crate::{
        campaign::LoadedCampaign,
        persist::*,
    },
};

/// provide the default campaign included with the bag
pub fn loaded_campaign() -> Result<LoadedCampaign> {
    LoadedCampaign::from_packed_bag(
        read_bytes(
            include_bytes!("../../std/discovery-campaign.mpack"),
            SerdeFormat::MessagePack,
        )?
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::win_db::Signature;

    /// a changed signature would lose the wins of the players
    #[test]
    fn levels_are_there_with_the_signatures_of_1_0_7() {
        let campaign = loaded_campaign().unwrap();
        assert_eq!(campaign.levels.len(), 16);
        let village = &campaign.levels[0].level;
        assert_eq!(village.name, "The Village");
        assert_eq!(
            Signature::new(village).unwrap().as_str(),
            "6EF45CA50F7BC31F61C2E0D5E02E39D2AD289B61",
        );
    }
}
