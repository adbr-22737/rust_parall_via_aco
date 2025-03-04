if let Some((k, ref mut stop_channels)) = use_early_stopping {
if match stop_channels { Ok((c_rx, s_tx)) => { // "master"
        let mut stop = iters_without_improvement >= k;
        for _ in 1..nthreads {
            let Some(b) = c_rx.recv().await else {return Err(/*...*/);};
                stop = stop && b; }
        if let Err(e) = s_tx.send(stop) {return Err(/*...*/);}
        stop
    }, Err((c_tx, s_rx)) => { // "slaves"
        if let Err(e) = c_tx.send(iters_without_improvement >= k).await {return Err(/*...*/);}
        match s_rx.recv().await { Ok(stop) => stop,
            Err(e) => {return Err(/*...*/);} } }
} {break;} }
