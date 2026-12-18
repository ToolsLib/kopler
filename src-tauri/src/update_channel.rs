use semver::Version;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
}

// GitHub orders by creation date. Compare semantic versions instead so that
// beta.10 follows beta.2, and the final release replaces its release candidates.
pub(crate) fn newest_prerelease(releases: &[Release], floor: &Version) -> Option<Version> {
    releases
        .iter()
        .filter(|r| r.prerelease && !r.draft)
        .filter(|r| {
            r.assets
                .iter()
                .any(|a| a.name == "latest.json" && a.state == "uploaded")
        })
        .filter_map(|r| Version::parse(r.tag_name.strip_prefix('v')?).ok())
        .filter(|v| v.build.is_empty() && v.cmp_precedence(floor).is_gt())
        .max()
}

pub(crate) fn matches_channel(version: &Version, expected: Option<&Version>) -> bool {
    match expected {
        Some(tag) => version == tag,
        None => version.pre.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn version(value: &str) -> Version {
        Version::parse(value).unwrap()
    }

    fn release(tag: &str) -> Release {
        serde_json::from_value(json!({
            "tag_name": tag, "prerelease": true, "draft": false,
            "assets": [{"name": "latest.json", "state":"uploaded"}]
        }))
        .unwrap()
    }

    #[test]
    fn only_published_versioned_previews_with_manifests_qualify() {
        let releases = [
            Release {
                draft: true,
                ..release("v5.0.0-beta.1")
            },
            Release {
                prerelease: false,
                ..release("v4.0.0")
            },
            Release {
                assets: vec![],
                ..release("v3.0.0-beta.1")
            },
            Release {
                assets: vec![Asset {
                    name: "latest.json".into(),
                    state: "starter".into(),
                }],
                ..release("v3.0.0-beta.2")
            },
            release("candidate-2.0.0-123"),
            release("v1.0.0-beta.1/other"),
            release("v1.0.0-beta.10"),
            release("v1.0.0-beta.2"),
        ];
        assert_eq!(
            newest_prerelease(&releases, &version("0.9.9")),
            Some(version("1.0.0-beta.10"))
        );
        for floor in ["1.0.0-beta.10", "1.0.0-rc.1", "1.0.0", "1.1.0"] {
            assert_eq!(newest_prerelease(&releases, &version(floor)), None);
        }
    }

    #[test]
    fn stable_feed_excludes_previews_and_preview_feed_must_match_its_tag() {
        let beta = version("1.0.0-beta.1");
        assert!(!matches_channel(&beta, None));
        assert!(matches_channel(&version("1.0.0"), None));
        assert!(matches_channel(&beta, Some(&beta)));
        assert!(!matches_channel(&version("1.0.0"), Some(&beta)));
        assert!(!matches_channel(&version("1.0.0-beta.2"), Some(&beta)));
    }
}
