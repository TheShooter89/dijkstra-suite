#[cfg(feature = "csv")]
use crate::csv::{
    self,
    load::{LoadCSV, LoadCSVOptions},
};
use crate::{
    error::DijkstraError,
    graph::Graph,
    strategy::{self, LoadDataStrategy},
};

pub trait GraphLoader {
    fn load<SelectedStrategy: LoadDataStrategy>(
        source: SelectedStrategy::Source,
    ) -> Result<SelectedStrategy::Output, DijkstraError> {
        SelectedStrategy::run(source, SelectedStrategy::Opts::default())
    }

    fn load_with_opts<SelectedStrategy: LoadDataStrategy>(
        source: SelectedStrategy::Source,
        options: SelectedStrategy::Opts,
    ) -> Result<SelectedStrategy::Output, DijkstraError> {
        SelectedStrategy::run(source, options)
    }
}

#[cfg(feature = "csv")]
pub trait GraphLoaderShorthands {
    fn load_csv(
        source: String,
    ) -> Result<<LoadCSV as strategy::LoadDataStrategy>::Output, DijkstraError> {
        LoadCSV::run(source, LoadCSVOptions::default())
    }

    fn load_csv_with_opts(
        source: String,
        options: LoadCSVOptions,
    ) -> Result<<LoadCSV as strategy::LoadDataStrategy>::Output, DijkstraError> {
        LoadCSV::run(source, options)
    }
}

#[cfg(test)]
mod test {
    #[cfg(feature = "csv")]
    use crate::csv::load::{LoadCSV, LoadCSVOptions};

    #[cfg(feature = "csv")]
    use crate::graph::load::{GraphLoader, GraphLoaderShorthands};

    use crate::{
        dijkstra_path,
        error::DijkstraError,
        graph::Graph,
        strategy::{LoadDataStrategy, LoadStrategy},
    };

    #[test]
    #[cfg(feature = "csv")]
    fn test_graph_load_csv() {
        let file_path: String = "assets/example_2.csv".into();

        // let graph = LoadStrategy::execute::<LoadCSV>(file_path.clone()).unwrap();
        // let graph = Graph::load_csv(file_path.clone());
        // let graph = Graph::<(i32, i32), f32>::load_csv(file_path.clone()).unwrap();
        // let graph = Graph::<(i32, i32), f32>::load::<LoadCSV>(file_path.clone()).unwrap();

        let (graph, (x, y)) = Graph::<(i32, i32), f32>::load_from_csv_file::<LoadCSV>(
            file_path.clone(),
            LoadCSVOptions::default(),
        )
        .unwrap();

        // let opts = LoadCSVOptions { has_header: true };
        // LoadStrategy::execute_with_opts::<LoadCSV>(file_path, opts);
        let path = dijkstra_path(&graph, (1, 0), (3, 3));
        println!("FASTEST PATH: {:#?}", path);

        // assert_eq!(4, 2);
    }
}
