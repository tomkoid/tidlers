use clap::Parser;
use tidlers::client::models::{
    ResourceType,
    playback::{AudioQuality, VideoQuality},
};

#[derive(Parser, Debug)]
pub struct Args {
    #[clap(subcommand)]
    pub command: Commands,

    /// Enable TidalClient debug mode for more verbose output
    #[clap(short, long, default_value_t = false)]
    pub debug: bool,

    /// Trace requests and responses for the command being executed
    #[clap(short, long, default_value_t = false)]
    pub trace: bool,

    /// Use PKCE authentication flow instead of device-code OAuth when login is required
    #[clap(long, default_value_t = false)]
    pub pkce: bool,
}

#[derive(Parser, Debug)]
pub enum Commands {
    /// Show user's own information
    UserInfo,

    /// Show user information
    User {
        /// User ID
        user_id: String,
    },

    /// Show the authenticated user's v2 profile
    MyProfile,

    /// List public playlists for a user ID
    UserPublicPlaylists {
        user_id: String,
        #[clap(short, long, default_value = "50")]
        limit: u32,
        #[clap(short, long, default_value = "0")]
        offset: u32,
    },

    /// Show the authenticated user's purchase history
    Purchases {
        #[clap(short, long, default_value = "50")]
        limit: u32,
        #[clap(short, long, default_value = "0")]
        offset: u32,
    },

    /// Manage playlist shares and collaborator invitations
    Shares {
        #[clap(subcommand)]
        command: ShareCommands,
    },

    /// List user's playlists
    Playlists,

    /// Show user's collection
    Collection {
        #[clap(subcommand)]
        command: CollectionCommands,
    },

    /// Show user's activity
    Activity {
        /// Year of activity to show
        #[clap(short, long, default_value = None)]
        year: Option<i32>,

        /// Month of activity to show
        #[clap(short, long, default_value = None)]
        month: Option<u32>,
    },

    /// Show user's subscription details
    Subscription,

    /// Mixes
    Mix {
        #[clap(subcommand)]
        command: MixCommands,
    },

    /// Show user's home feed
    Home,

    /// Show user's activity feed
    ActivityFeed {
        /// Mark all feed entries as seen after fetching them
        #[clap(long, default_value_t = false)]
        mark_seen: bool,
    },

    /// Show user's uploads
    Uploads,

    /// Show details of a specific track
    Track {
        #[clap(required = true)]
        track_id: String,

        #[clap(subcommand)]
        command: TrackCommands,
    },

    /// Show details of a specific track
    Video {
        #[clap(required = true)]
        track_id: String,

        #[clap(subcommand)]
        command: VideoCommands,
    },

    /// Show details of a specific album
    Album {
        #[clap(subcommand)]
        command: AlbumCommands,

        /// Album ID
        album_id: String,
    },

    /// Show details of a specific artist
    Artist {
        #[clap(subcommand)]
        command: ArtistCommands,

        /// Artist ID
        artist_id: String,
    },

    /// Search
    Search {
        #[clap(subcommand)]
        command: SearchCommands,

        /// Query
        query: String,
    },

    /// Pages
    Page {
        #[clap(subcommand)]
        command: PageCommands,
    },

    /// Logout the user
    Logout,
}

#[derive(Parser, Debug, Clone)]
pub enum SearchCommands {
    /// Show search results
    Direct,

    /// Show search suggestions for query
    Suggestions,
}

#[derive(Parser, Debug, Clone)]
pub enum PageCommands {
    Custom {
        /// Page slug
        slug: String,
    },

    /// Show explore page
    Explore,

    /// Show Indie Rock page
    IndieRock,

    /// Show the personalized For You page
    ForYou,

    /// Show the authenticated user's mixes page
    MyMixes,

    /// Show an artist's page modules
    Artist { artist_id: String },

    /// Show a mix's complete page payload
    Mix { mix_id: String },

    /// Show a mix's page metadata
    MixInfo { mix_id: String },
}

#[derive(Parser, Debug, Clone)]
pub enum AlbumCommands {
    /// Show album info
    Info,

    /// Show album items
    Items,

    /// Show album credits
    Credits,

    /// Show album items credits
    ItemsCredits,

    /// Show album review
    Review,

    /// Show album metadata from the public OpenAPI endpoint
    OpenApi,
}

#[derive(Parser, Debug, Clone)]
pub enum ArtistCommands {
    /// Show artist's info
    Info,
    /// Show artist's top tracks
    TopTracks,
    /// Show artist's bio
    Bio,
    /// Show artist's links
    Links,
    /// Show artist's albums
    Albums,
    /// Show artist's mix
    Mix,
    /// Show artist's videos
    Videos,
    /// Show artist's related artists
    Similar,
    /// Show artist radio tracks
    Radio,
    /// Show artist albums by category (ALBUMS, EPSANDSINGLES, COMPILATIONS)
    FilteredAlbums { filter: String },
    /// Show the public OpenAPI artist profile
    Profile,
    /// Show the artist profile and artwork relationships used by the editor
    EditableProfile,
    /// Update the artist's display name and/or handle
    UpdateProfile {
        #[clap(long)]
        name: Option<String>,
        #[clap(long)]
        handle: Option<String>,
    },
    /// Replace the artist biography text
    UpdateBiography { text: String },
    /// Clear a profileArt, bannerArt, or logoArt relationship
    ClearArt { relationship: String },
}

#[derive(Parser, Debug, Clone)]
pub enum CollectionCommands {
    /// Show details of a specific playlist
    Playlist {
        #[clap(subcommand)]
        command: PlaylistCommands,
    },

    Folder {
        #[clap(subcommand)]
        command: FolderCommands,
    },

    SaveForLater {
        #[clap(subcommand)]
        command: SaveForLaterCommands,
    },

    /// Show collection artists
    Artists,

    /// Add a type to favorites
    Favorite {
        /// Type to add to favorites (tracks or albums)
        #[clap(short = 't', long, value_enum)]
        resource_type: ArgResourceType,

        /// ID of the resource to add to favorites
        id: String,

        /// Remove from favorites instead of adding
        #[clap(short, long, default_value_t = false)]
        remove: bool,
    },

    /// List favorite playlist IDs
    FavoritePlaylistIds,

    /// List favorite video IDs
    FavoriteVideoIds,

    /// Show favorite artists
    FavoriteArtists {
        #[clap(short, long, default_value = "50")]
        limit: u32,
        #[clap(short, long, default_value = "0")]
        offset: u32,
    },

    /// Show favorite mixes and radio entries
    FavoriteMixes {
        #[clap(short, long, default_value = "50")]
        limit: u32,
        #[clap(short, long, default_value = "0")]
        offset: u32,
    },

    /// Show favorite tracks
    Tracks {
        /// Limit number of favorites to show (default 100)
        #[clap(short, long, default_value = "100")]
        limit: u32,

        /// Offset for favorites to show (default 0)
        #[clap(short, long, default_value = "0")]
        offset: u32,
    },

    /// Show favorite albums
    Albums {
        /// Limit number of favorites to show (default 100)
        #[clap(short, long, default_value = "100")]
        limit: u32,

        /// Offset for favorites to show (default 0)
        #[clap(short, long, default_value = "0")]
        offset: u32,
    },
}

#[derive(Parser, Debug, Clone)]
pub enum FolderCommands {
    Create {
        /// Folder name
        name: String,

        /// Parent ID to create the folder in
        #[clap(short, long)]
        parent_id: Option<String>,
    },
    Rename {
        folder_trn: String,
        name: String,
    },
    /// Move multiple playlist UUIDs into a folder
    MovePlaylists {
        folder_id: String,
        playlist_ids: Vec<String>,
    },
    List {
        folder_id: String,
        #[clap(long)]
        include_only: Option<String>,
        #[clap(long, default_value = "50")]
        limit: u32,
        #[clap(long, default_value = "0")]
        offset: u32,
        #[clap(long)]
        cursor: Option<String>,
    },
    Remove {
        /// Folder ID (without the trn:folder prefix)
        id: String,
    },
    Flattened,
}

#[derive(Parser, Debug, Clone)]
pub enum SaveForLaterCommands {
    Add {
        /// ID
        id: String,

        resource_type: ArgResourceType,
    },
    Remove {
        /// ID
        id: String,

        resource_type: ArgResourceType,
    },
    List,
}

#[derive(Parser, Debug, Clone)]
pub enum PlaylistCommands {
    /// Show details of a specific playlist
    Info {
        /// Playlist UUID
        playlist_id: String,
    },
    /// Show items of a specific playlist
    Items {
        /// Playlist UUID
        playlist_id: String,
    },
    RecommendationsItems {
        /// Playlist UUID
        playlist_id: String,
    },
    Create {
        /// Playlist name
        name: String,
        /// Playlist description
        #[clap(short, long, default_value = "")]
        description: String,
        /// Folder ID to create the playlist in
        #[clap(short, long)]
        folder_id: Option<String>,
        /// Sharing level (PUBLIC or PRIVATE)
        #[clap(short, long)]
        sharing_level: Option<ArgSharingLevel>,
    },
    Update {
        /// Playlist UUID
        playlist_id: String,
        name: String,
        #[clap(short, long, default_value = "")]
        description: String,
        /// Access type, for example PUBLIC or PRIVATE
        #[clap(long, default_value = "PUBLIC")]
        access_type: String,
    },
    Delete {
        /// Playlist ID (UUID)
        playlist_id: String,
    },
    /// Set a playlist's public or private visibility
    SetVisibility {
        /// Playlist UUID
        playlist_id: String,
        #[clap(value_enum)]
        visibility: ArgSharingLevel,
    },

    /// List playlists
    List,
    /// List public playlists
    ListPublic,

    /// Playlist metadata
    Metadata {
        /// Playlist UUID
        playlist_id: String,
    },

    /// Add items to a playlist
    AddItems {
        /// Playlist UUID
        playlist_id: String,
        /// IDs of items to add (comma-separated)
        item_ids: String,
    },

    /// Remove item from a playlist
    RemoveItems {
        /// Playlist UUID
        playlist_id: String,
        /// Indices of item to remove (defined by custom order)
        indices: Vec<u64>,
    },
    /// Move playlist rows to a new zero-based index
    MoveItems {
        /// Playlist UUID
        playlist_id: String,
        /// Destination zero-based index
        to_index: u64,
        /// Current zero-based row indices to move
        indices: Vec<u64>,
    },
    /// Restore rows from index:track-id pairs (for example 2:12345 3:67890)
    RestoreItems {
        /// Playlist UUID
        playlist_id: String,
        /// Original index and track ID separated by a colon
        rows: Vec<String>,
    },
}

#[derive(Parser, Debug, Clone)]
pub enum ShareCommands {
    /// Create a playlist collaborator invitation
    CreateInvite {
        /// Playlist UUID
        playlist_id: String,
    },
    /// Delete a share by its share ID
    Delete { share_id: String },
    /// List the owner and collaborators of a playlist
    Members {
        /// Playlist UUID
        playlist_id: String,
    },
}

#[derive(Parser, Debug, Clone)]
pub enum MixCommands {
    /// Show items of a specific mix
    Items {
        /// Mix ID
        mix_id: String,

        /// Limit number of items to show (default 100)
        #[clap(short, long, default_value = "100")]
        limit: u32,

        /// Offset for items to show (default 0)
        #[clap(short, long, default_value = "0")]
        offset: u32,
    },

    /// Show arrival mixes
    ArrivalMixes,
}

#[derive(Parser, Debug, Clone)]
pub enum TrackCommands {
    /// Show track info
    Info {
        #[clap(short, long, default_value_t = ArgAudioQuality::High, value_enum)]
        quality: ArgAudioQuality,
    },

    /// Show track radio
    Radio {
        /// Limit number of items to show (default 100)
        #[clap(short, long, default_value = "100")]
        limit: u32,

        /// Offset for items to show (default 0)
        #[clap(short, long, default_value = "0")]
        offset: u32,
    },

    Lyrics,
    Credits,
}

#[derive(Parser, Debug, Clone)]
pub enum VideoCommands {
    /// Show video info
    Info {
        #[clap(short, long, default_value_t = ArgVideoQuality::High, value_enum)]
        quality: ArgVideoQuality,
    },
}

#[derive(clap::ValueEnum, Clone, Default, Debug)]
pub enum ArgSharingLevel {
    #[clap(name = "PUBLIC")]
    Public,
    #[clap(name = "PRIVATE")]
    #[default]
    Private,
}

#[derive(clap::ValueEnum, Clone, Default, Debug)]
pub enum ArgAudioQuality {
    #[clap(name = "low")]
    Low,
    #[clap(name = "high")]
    #[default]
    High,
    #[clap(name = "lossless")]
    Lossless,
    #[clap(name = "hires")]
    HiRes,
    #[clap(name = "hiresl")]
    HiResLossless,
}

#[derive(clap::ValueEnum, Clone, Default, Debug)]
pub enum ArgVideoQuality {
    #[clap(name = "low")]
    Low,
    #[clap(name = "medium")]
    Medium,
    #[clap(name = "high")]
    #[default]
    High,
}

#[derive(clap::ValueEnum, Clone, Default, Debug)]
pub enum ArgResourceType {
    #[clap(name = "tracks")]
    #[default]
    Tracks,
    #[clap(name = "albums")]
    Albums,
    #[clap(name = "videos")]
    Videos,
    #[clap(name = "playlists")]
    Playlists,
}

impl ArgAudioQuality {
    pub fn to_api_quality(&self) -> AudioQuality {
        match self {
            ArgAudioQuality::Low => AudioQuality::Low,
            ArgAudioQuality::High => AudioQuality::High,
            ArgAudioQuality::Lossless => AudioQuality::Lossless,
            ArgAudioQuality::HiRes => AudioQuality::HiRes,
            ArgAudioQuality::HiResLossless => AudioQuality::HiResLossless,
        }
    }
}

impl ArgVideoQuality {
    pub fn to_api_quality(&self) -> VideoQuality {
        match self {
            ArgVideoQuality::Low => VideoQuality::Low,
            ArgVideoQuality::Medium => VideoQuality::Medium,
            ArgVideoQuality::High => VideoQuality::High,
        }
    }
}

impl ArgResourceType {
    pub fn to_resource_type(&self) -> ResourceType {
        match self {
            ArgResourceType::Tracks => ResourceType::Tracks,
            ArgResourceType::Albums => ResourceType::Albums,
            ArgResourceType::Videos => ResourceType::Videos,
            ArgResourceType::Playlists => ResourceType::Playlists,
        }
    }
}
