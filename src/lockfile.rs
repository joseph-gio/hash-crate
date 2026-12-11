use std::collections::HashMap;

use serde::Deserialize;
use serde::de::Visitor;

#[derive(Debug, Deserialize)]
pub struct Lockfile {
    pub version: u32,
    #[serde(rename = "package")]
    pub packages: Packages,
}

#[derive(Debug)]
pub struct Packages(pub HashMap<String, Vec<Package>>);

#[derive(Debug, Deserialize)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub source: Option<String>,
    pub checksum: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<LockDependency>,
}

#[derive(Debug)]
pub struct LockDependency {
    pub name: String,
    pub version: Option<String>,
}

impl<'de> Deserialize<'de> for Packages {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct PackagesVisitor;

        impl<'de> Visitor<'de> for PackagesVisitor {
            type Value = HashMap<String, Vec<Package>>;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a list of packages")
            }
            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                let mut map = HashMap::with_capacity(seq.size_hint().unwrap_or(0));
                while let Some(package) = seq.next_element::<Package>()? {
                    map.entry(package.name.clone())
                        .or_insert_with(Vec::new)
                        .push(package);
                }
                Ok(map)
            }
        }

        deserializer.deserialize_seq(PackagesVisitor).map(Self)
    }
}

impl<'de> Deserialize<'de> for LockDependency {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct LockDependencyVisitor;

        impl<'de> Visitor<'de> for LockDependencyVisitor {
            type Value = LockDependency;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a dependency name and optional version")
            }
            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                let value = if let Some((name, version)) = v.split_once(' ') {
                    LockDependency {
                        name: name.to_owned(),
                        version: Some(version.to_owned()),
                    }
                } else {
                    LockDependency {
                        name: v.to_owned(),
                        version: None,
                    }
                };
                Ok(value)
            }
            fn visit_string<E>(self, mut v: String) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                let value = if let Some(i) = v.find(' ') {
                    LockDependency {
                        version: Some(v[i + 1..].to_owned()),
                        name: {
                            v.truncate(i);
                            v
                        },
                    }
                } else {
                    LockDependency {
                        name: v.to_owned(),
                        version: None,
                    }
                };
                Ok(value)
            }
        }

        deserializer.deserialize_string(LockDependencyVisitor)
    }
}
