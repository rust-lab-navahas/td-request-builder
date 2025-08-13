use std::marker::PhantomData;

struct Set;
struct Unset;

#[derive(Debug)]
enum Method {
    GET,
    POST,
    PUSH,
    PUT,
}

struct Header {
    host: String,
    user_agent: String,
    accept: String,
    accept_encoding: String,
    content_type: String,
    content_length: String,
}

struct RequestBuilder<MethodSet, UrlSet> {
    method: Option<Method>,
    headers: Vec<Header>,
    url: Option<String>,
    _method_state: PhantomData<MethodSet>,
    _url_state: PhantomData<UrlSet>,
}

impl RequestBuilder<Unset, Unset> {
    fn new() -> Self {
        Self {
            method: None,
            headers: vec![],
            url: None,
            _method_state: PhantomData,
            _url_state: PhantomData,
        }
    }
}

impl<UrlSet> RequestBuilder<Unset, UrlSet> {
    fn method(self, method: Method) -> RequestBuilder<Set, UrlSet> {
        RequestBuilder {
            method: Some(method),
            headers: self.headers,
            url: self.url,
            _method_state: PhantomData,
            _url_state: PhantomData,
        }
    }
}

impl<MethodSet> RequestBuilder<MethodSet, Unset> {
    fn url(self, url: String) -> RequestBuilder<MethodSet, Set> {
        RequestBuilder {
            method: self.method,
            headers: self.headers,
            url: Some(url),
            _method_state: PhantomData,
            _url_state: PhantomData,
        }
    }
}

impl RequestBuilder<Set, Set> {
    fn finalize(self) -> FinalizedRequest {
        FinalizedRequest {
            method: self.method.unwrap(),
            url: self.url.unwrap(),
        }
    }
}

struct FinalizedRequest {
    method: Method,
    url: String,
}

impl FinalizedRequest {
    fn send(self) {
        println!(
            "[request]: sending {:?} to {}\n[request]: sent successfully!",
            self.method, self.url
        );
    }
}

fn main() {

    let _req = RequestBuilder::new()
        .method(Method::GET)
        .url("https://example.com".to_string())
        .finalize()
        .send();

    //let _bad_req = RequestBuilder::new()
    //    .url("https://example.com".to_string())
    //    .finalize() 
    //    .send();

}
