use crate::args::FolderCommands;
use tidlers::{
    TidalClient,
    client::models::{OrderDirection, collection::folder::FolderOrder},
};

pub async fn execute(tidal: &mut TidalClient, command: FolderCommands) -> eyre::Result<()> {
    match command {
        FolderCommands::Create { name, parent_id } => {
            let parent = parent_id.clone();
            let folder = tidal.create_folder(name.clone(), parent_id, None).await?;
            println!(
                "Created folder '{}' in '{}':\n{:#?}",
                name,
                parent.as_deref().unwrap_or("root"),
                folder
            );
        }

        FolderCommands::Rename { folder_trn, name } => {
            tidal
                .rename_playlist_folder(folder_trn.clone(), name)
                .await?;
            println!("Renamed folder '{}'", folder_trn);
        }

        FolderCommands::MovePlaylists {
            folder_id,
            playlist_ids,
        } => {
            tidal
                .move_playlists_to_folder(folder_id.clone(), &playlist_ids)
                .await?;
            println!(
                "Moved {} playlist(s) into folder '{}'",
                playlist_ids.len(),
                folder_id
            );
        }

        FolderCommands::List {
            folder_id,
            include_only,
            limit,
            offset,
            cursor,
        } => {
            let folders = tidal
                .get_playlist_folders(
                    folder_id,
                    include_only,
                    Some(limit),
                    Some(offset),
                    Some(FolderOrder::Date),
                    Some(OrderDirection::Descending),
                    cursor,
                )
                .await?;
            println!("{:#?}", folders);
        }

        FolderCommands::Remove { id } => {
            tidal.remove_folder(&id).await?;
            println!("Removed folder '{}'", id);
        }

        FolderCommands::Flattened => {
            let flattened_folders = tidal
                .flattened_folders(
                    None,
                    None,
                    Some(FolderOrder::Date),
                    Some(OrderDirection::Ascending),
                )
                .await?;
            println!("Flattened folders: {:#?}", flattened_folders);
        }
    }

    Ok(())
}
