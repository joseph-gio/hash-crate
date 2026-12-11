use std::collections::HashMap;

use serde::Deserialize;
use serde::de::Visitor;

#[derive(Debug, Deserialize)]
pub struct WorkspaceManifest {
    pub workspace: WorkspaceTable,
}

#[derive(Debug, Deserialize)]
pub struct WorkspaceTable {
    pub dependencies: Dependencies,
}

#[derive(Debug, Deserialize)]
pub struct PackageManifest {
    pub package: PackageInfo,
    #[serde(default)]
    pub dependencies: Dependencies,
    #[serde(default)]
    #[serde(rename = "dev-dependencies")]
    pub dev_dependencies: Dependencies,
    #[serde(default)]
    #[serde(rename = "build-dependencies")]
    pub build_dependencies: Dependencies,
}

#[derive(Debug, Deserialize)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Default)]
pub struct Dependencies(pub Vec<Dependency>);

#[derive(Debug)]
pub struct Dependency {
    pub name: String,
    pub specifier: DependencySpecifier,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum DependencySpecifier {
    Version(String),
    Structured {
        version: Option<String>,
        path: Option<String>,
        git: Option<String>,
        rev: Option<String>,
        branch: Option<String>,
    },
}

impl<'de> Deserialize<'de> for Dependencies {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct DependenciesVisitor;

        impl<'de> Visitor<'de> for DependenciesVisitor {
            type Value = Vec<Dependency>;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a table of dependencies")
            }
            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut list = Vec::with_capacity(map.size_hint().unwrap_or(0));
                while let Some((name, specifier)) = map.next_entry()? {
                    list.push(Dependency { name, specifier });
                }
                Ok(list)
            }
        }

        deserializer.deserialize_map(DependenciesVisitor).map(Self)
    }
}
