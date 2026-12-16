use std::collections::VecDeque;

use bytes::Bytes;
use hyper::{Method, Request};
use serde::Deserialize;

use crate::Error;

pub type SocketAddress = (String, u16);

#[derive(Default)]
pub struct AccessPoints {
    accesspoint: VecDeque<SocketAddress>,
    dealer: VecDeque<SocketAddress>,
    spclient: VecDeque<SocketAddress>,
}

#[derive(Deserialize, Default)]
pub struct ApResolveData {
    accesspoint: Vec<String>,
    dealer: Vec<String>,
    spclient: Vec<String>,
}

impl ApResolveData {
    // These addresses probably do some geo-location based traffic management or at least DNS-based
    // load balancing. They are known to fail when the normal resolvers are up, so that's why they
    // should only be used as fallback.
    fn fallback() -> Self {
        Self {
            accesspoint: vec![String::from("ap.spotify.com:443")],
            dealer: vec![String::from("dealer.spotify.com:443")],
            spclient: vec![String::from("spclient.wg.spotify.com:443")],
        }
    }
}

impl AccessPoints {
    fn is_any_empty(&self) -> bool {
        self.accesspoint.is_empty() || self.dealer.is_empty() || self.spclient.is_empty()
    }
}

component! {
    ApResolver : ApResolverInner {
        data: AccessPoints = AccessPoints::default(),
    }
}

impl ApResolver {
    // return a port if a proxy URL and/or a proxy port was specified. This is useful even when
    // there is no proxy, but firewalls only allow certain ports (e.g. 443 and not 4070).
    pub fn port_config(&self) -> Option<u16> {
        if self.session().config().proxy.is_some() || self.session().config().ap_port.is_some() {
            Some(self.session().config().ap_port.unwrap_or(443))
        } else {
            None
        }
    }

    fn process_ap_strings(&self, data: Vec<String>) -> VecDeque<SocketAddress> {
        let filter_port = self.port_config();
        data.into_iter()
            .filter_map(|ap| {
                let mut split = ap.rsplitn(2, ':');
                let port = split.next()?;
                let port: u16 = port.parse().ok()?;
                let host = split.next()?.to_owned();
                match filter_port {
                    Some(filter_port) if filter_port != port => None,
                    _ => Some((host, port)),
                }
            })
            .collect()
    }

    fn parse_resolve_to_access_points(&self, resolve: ApResolveData) -> AccessPoints {
        AccessPoints {
            accesspoint: self.process_ap_strings(resolve.accesspoint),
            dealer: self.process_ap_strings(resolve.dealer),
            spclient: self.process_ap_strings(resolve.spclient),
        }
    }

    pub async fn try_apresolve(&self) -> Result<ApResolveData, Error> {
        let req = Request::builder()
            .method(Method::GET)
            .uri("https://apresolve.spotify.com/?type=accesspoint&type=dealer&type=spclient")
            .body(Bytes::new())?;

        let body = self.session().http_client().request_body(req).await?;
        let data: ApResolveData = serde_json::from_slice(body.as_ref())?;

        Ok(data)
    }

    async fn apresolve(&self) {
        let result = self.try_apresolve().await;

        self.lock(|inner| {
            let (data, error) = match result {
                Ok(data) => (data, None),
                Err(e) => (ApResolveData::default(), Some(e)),
            };

            inner.data = self.parse_resolve_to_access_points(data);

            if inner.data.is_any_empty() {
                warn!("Failed to resolve all access points, using fallbacks");
                if let Some(error) = error {
                    warn!("Resolve access points error: {error}");
                }

                let fallback = self.parse_resolve_to_access_points(ApResolveData::fallback());
                inner.data.accesspoint.extend(fallback.accesspoint);
                inner.data.dealer.extend(fallback.dealer);
                inner.data.spclient.extend(fallback.spclient);
            }
        })
    }

    fn is_any_empty(&self) -> bool {
        self.lock(|inner| inner.data.is_any_empty())
    }

    pub(crate) fn has_alternate_ap(&self, current: &SocketAddress) -> bool {
        self.lock(|inner| {
            inner
                .data
                .accesspoint
                .front()
                .is_some_and(|ap| ap != current && (current.1 != 443 || ap.1 == 443))
        })
    }

    pub async fn resolve(&self, endpoint: &str) -> Result<SocketAddress, Error> {
        if self.is_any_empty() {
            self.apresolve().await;
        }

        self.lock(|inner| {
            let access_point = match endpoint {
                // take the first position instead of the last with `pop`, because Spotify returns
                // access points with ports 4070, 443 and 80 in order of preference from highest
                // to lowest.
                "accesspoint" => inner.data.accesspoint.pop_front(),
                "dealer" => inner.data.dealer.pop_front(),
                "spclient" => inner.data.spclient.pop_front(),
                _ => {
                    return Err(Error::unimplemented(format!(
                        "No implementation to resolve access point {endpoint}"
                    )));
                }
            };

            let access_point = access_point.ok_or_else(|| {
                Error::unavailable(format!("No access point available for endpoint {endpoint}"))
            })?;

            Ok(access_point)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::SessionConfig, session::Session};

    fn session_with_accesspoints(accesspoints: &[&str]) -> Session {
        let session = Session::new(SessionConfig::default(), None);
        let resolver = session.apresolver();
        let data = resolver.parse_resolve_to_access_points(ApResolveData {
            accesspoint: accesspoints
                .iter()
                .map(|address| (*address).to_owned())
                .collect(),
            dealer: vec!["dealer.test:443".to_owned()],
            spclient: vec!["spclient.test:443".to_owned()],
        });
        resolver.lock(|inner| inner.data = data);
        session
    }

    #[tokio::test]
    async fn a_cached_login_moves_past_a_stalled_first_access_point() {
        use crate::{authentication::Credentials, protocol::authentication::AuthenticationType};
        use tokio::{
            net::TcpListener,
            time::{Duration, timeout},
        };

        let slow = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let other = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let session = session_with_accesspoints(&[
            &slow.local_addr().unwrap().to_string(),
            &other.local_addr().unwrap().to_string(),
        ]);
        let credentials = Credentials {
            auth_type: AuthenticationType::AUTHENTICATION_STORED_SPOTIFY_CREDENTIALS,
            ..Default::default()
        };
        let connect = session.connect(credentials, false);
        tokio::select! {
            _ = connect => panic!("neither server answered"),
            result = timeout(Duration::from_secs(3), async {
                let _first = slow.accept().await.unwrap();
                other.accept().await.unwrap()
            }) => { result.expect("still waiting on the first server"); }
        }
    }

    #[tokio::test]
    async fn a_duplicate_or_other_port_does_not_shorten_a_443_attempt() {
        let session = session_with_accesspoints(&["a:443", "a:443", "b:4070"]);
        let ap = session.apresolver().resolve("accesspoint").await.unwrap();
        assert!(!session.apresolver().has_alternate_ap(&ap));
        let session = session_with_accesspoints(&["b:4070"]);
        assert!(!session.apresolver().has_alternate_ap(&ap));
        let session = session_with_accesspoints(&["b:443"]);
        assert!(session.apresolver().has_alternate_ap(&ap));
    }
}
