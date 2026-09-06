use actix_web::{HttpRequest, HttpResponse, get, web};
use actix_ws::Message;
use futures_util::StreamExt;
use tecmap_rt_ingestor::enums::IngestorMessage;
use tokio::sync::broadcast::Sender;

use crate::model::{vehicles::fetch_vehicles_in_viewbox, viewbox::Viewbox};

#[get("/ws/vehicles")]
pub async fn websocket(
    redis: web::Data<redis::aio::ConnectionManager>,
    msg_tx: web::Data<Sender<IngestorMessage>>,
    req: HttpRequest,
    body: web::Payload,
) -> actix_web::Result<HttpResponse> {
    let (response, mut session, mut msg_stream) = actix_ws::handle(&req, body)?;

    actix_web::rt::spawn(async move {
        let mut msg_rx = msg_tx.subscribe();
        let mut client_viewbox = Viewbox::default();
        let mut connection = redis.get_ref().clone();

        loop {
            tokio::select! {
                // Tx msg
                Ok(ingestor_msg) = msg_rx.recv() => {
                    match ingestor_msg {
                        IngestorMessage::VehiclePositionsUpdated => {
                            if let Ok(vehicles) = fetch_vehicles_in_viewbox(
                                &mut connection,
                                &client_viewbox
                            ).await
                                && let Ok(json) = serde_json::to_string(&vehicles)
                                    && session.text(json).await.is_err() {
                                        break;
                                    }
                        }
                    }
                }
                // Ws msg
                Some(Ok(msg)) = msg_stream.next() => {
                    match msg {
                        Message::Ping(bytes) => {
                            if session.pong(&bytes).await.is_err() {
                                break
                            }
                        }
                        Message::Close(_) => break,
                        Message::Text(text) => {
                            if let Ok(bbox_update) = serde_json::from_str::<Viewbox>(&text) {
                                client_viewbox = bbox_update;
                            }

                            if let Ok(vehicles) = fetch_vehicles_in_viewbox(
                                &mut connection,
                                &client_viewbox
                            ).await
                                && let Ok(json) = serde_json::to_string(&vehicles)
                                    && session.text(json).await.is_err() {
                                        break;
                                    }
                        },
                        _ => {}
                    };
                }
                else => break,
            }
        }
    });

    Ok(response)
}
