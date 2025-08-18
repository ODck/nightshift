use bevy_ecs::{entity::Entity, prelude::{Schedule, World}};
use crate::{
    components::metadata::{ComponentMetadataRegistry, create_core_metadata_registry},
    plugin::Plugin
};

/// The central struct for building and running a Nightshift application.
///
/// # Why this system exists
/// The App serves as the main entry point for the engine, managing the ECS world,
/// system scheduling, and plugin registration. It provides a unified interface
/// for both runtime and editor scenarios.
///
/// # How it interacts with the world and scheduler
/// - Owns the ECS World containing all entities and components
/// - Manages the Schedule that executes systems in order
/// - Coordinates plugin registration and initialization
/// - Stores component metadata registry for editor integration
/// - Provides clean separation between runtime and editor concerns
///
/// # Example: Spawning and querying entities
/// ```
/// use engine_core::app::Core;
/// use engine_core::components::{Transform, CoreBundle};
///
/// let mut app_core = Core::default();
///
/// // Spawn an entity with CoreBundle (Transform + Name)
/// let entity = app_core.world_mut().spawn(CoreBundle::new("Player")).id();
///
/// // Query entities with Transform
/// let mut query = app_core.world().query::<&Transform>();
/// for transform in query.iter(app_core.world()) {
///     println!("Transform: {:?}", transform);
/// }
/// ```
pub struct Core {
    /// ECS World containing all entities, components, and resources
    world: World,
    /// System scheduler for executing game logic
    schedule: Schedule,
    /// Component metadata registry for editor integration and type information
    /// 
    /// # Why this exists here
    /// The Core owns the metadata registry because:
    /// - It needs to be accessible to both runtime and editor systems
    /// - Plugins need to register metadata when they add new component types
    /// - Editor systems need to query metadata for UI rendering
    /// - It provides a centralized location for all component type information
    component_metadata: ComponentMetadataRegistry,
}

impl Default for Core {
    /// Creates a default Core with essential components registered.
    ///
    /// # How metadata is initialized
    /// The metadata registry is populated with core engine components
    /// (Transform, Name, Velocity) during Core creation, ensuring
    /// immediate editor functionality for essential types.
    fn default() -> Self {
        Self {
            world: World::new(),
            schedule: Schedule::default(),
            component_metadata: create_core_metadata_registry(),
        }
    }
}

impl Core {
    /// Creates a new App for runtime use.
    ///
    /// # Why this system exists
    /// Provides the core engine functionality without any editor-specific
    /// overhead or dependencies.
    ///
    /// # How metadata is handled
    /// Even runtime applications get the metadata registry for consistency
    /// and to support runtime introspection if needed.
    ///
    /// # Example
    /// ```
    /// use engine_core::app::Core;
    /// let mut app = Core::new();
    /// app.update(); // Run one frame
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a plugin to the application.
    ///
    /// # Why this system exists
    /// Plugins provide modular functionality registration, allowing both
    /// engine systems and external tools to extend the App capabilities.
    ///
    /// # How it interacts with the world and scheduler
    /// Plugins can register systems in the schedule, add resources to the world,
    /// register new component types with metadata, and configure application
    /// behavior through a clean API.
    ///
    /// # Example: Adding a plugin with metadata registration
    /// ```
    /// use engine_core::app::Core;
    /// use engine_core::plugin::Plugin;
    /// use engine_core::components::ComponentMetadata;
    /// 
    /// struct PhysicsPlugin;
    /// impl Plugin for PhysicsPlugin {
    ///     fn build(&self, app: &mut Core) {
    ///         // Register new component types with metadata
    ///         app.register_component_metadata::<RigidBody>(
    ///             ComponentMetadata::new("Rigid Body")
    ///                 .with_description("Physics body with mass and collision")
    ///                 .with_icon("🏗️")
    ///                 .with_category("Physics")
    ///         );
    ///         
    ///         // Register physics systems
    ///         app.schedule_mut().add_systems(physics_system);
    ///     }
    /// }
    /// ```
    pub fn add_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        plugin.build(self);
        self
    }

    /// Registers metadata for a component type.
    ///
    /// # Why this system exists
    /// Allows plugins and application code to register metadata for custom
    /// component types, enabling rich editor integration and introspection.
    ///
    /// # How it interacts with the world and scheduler
    /// This is purely descriptive metadata - it doesn't affect ECS operations
    /// or performance, but enables enhanced editor and debugging functionality.
    ///
    /// # Example: Registering custom component metadata
    /// ```
    /// use engine_core::app::Core;
    /// use engine_core::components::ComponentMetadata;
    /// 
    /// #[derive(Debug, Clone)]
    /// struct Health {
    ///     current: f32,
    ///     max: f32,
    /// }
    /// 
    /// let mut app = Core::new();
    /// app.register_component_metadata::<Health>(
    ///     ComponentMetadata::new("Health")
    ///         .with_description("Entity health points")
    ///         .with_icon("❤️")
    ///         .with_category("Gameplay")
    /// );
    /// ```
    pub fn register_component_metadata<T: 'static>(
        &mut self,
        metadata: crate::components::ComponentMetadata,
    ) -> &mut Self {
        self.component_metadata.register::<T>(metadata);
        self
    }

    /// Gets the component metadata registry.
    ///
    /// # Why this system exists
    /// Editor systems and debugging tools need access to component metadata
    /// for rendering appropriate UI and providing rich introspection.
    ///
    /// # Example: Querying component metadata
    /// ```
    /// use engine_core::app::Core;
    /// use engine_core::components::Transform;
    /// 
    /// let app = Core::default();
    /// let metadata = app.component_metadata().get::<Transform>();
    /// if let Some(meta) = metadata {
    ///     println!("Component: {} - {}", meta.name, meta.description.unwrap_or("No description"));
    /// }
    /// ```
    pub fn component_metadata(&self) -> &ComponentMetadataRegistry {
        &self.component_metadata
    }

    /// Gets the component metadata registry mutably.
    ///
    /// # Why this system exists
    /// Advanced scenarios may need to modify metadata after initial registration,
    /// though this is discouraged in favor of proper initial setup.
    pub fn component_metadata_mut(&mut self) -> &mut ComponentMetadataRegistry {
        &mut self.component_metadata
    }

    /// Runs the main schedule once.
    ///
    /// # Why this system exists
    /// Executes all registered systems in dependency order, updating
    /// game state for one frame or simulation step.
    ///
    /// # How it interacts with the world and scheduler
    /// The schedule runs systems that query and modify the World,
    /// implementing game logic, physics, rendering preparation, etc.
    /// Metadata is not involved in this process - it's purely for introspection.
    ///
    /// # Example: Manual update loop
    /// ```
    /// use engine_core::app::Core;
    /// 
    /// let mut app = Core::new();
    /// loop {
    ///     app.update(); // Run one frame
    ///     // Handle events, rendering, etc.
    /// }
    /// ```
    pub fn update(&mut self) {
        self.schedule.run(&mut self.world);
    }

    /// Runs the application in a continuous loop.
    ///
    /// # Why this system exists
    /// Provides a simple entry point for runtime applications that
    /// need continuous execution without external event loops.
    ///
    /// This method executes all registered systems in order repeatedly.
    /// For editor applications, prefer manual `update()` calls.
    pub fn run(&mut self) -> ! {
        loop {
            self.update();
        }
    }

    /// Access the ECS world for queries and operations.
    ///
    /// # Example: Querying entities
    /// ```
    /// use engine_core::app::Core;
    /// use engine_core::components::Transform;
    /// 
    /// let app = Core::default();
    /// let mut query = app.world().query::<&Transform>();
    /// for transform in query.iter(app.world()) {
    ///     println!("Position: {:?}", transform.translation);
    /// }
    /// ```
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Access the ECS world mutably for modifications.
    ///
    /// # Example: Spawning entities
    /// ```
    /// use engine_core::app::Core;
    /// use engine_core::components::{Transform, CoreBundle};
    /// 
    /// let mut app = Core::default();
    /// let entity = app.world_mut().spawn(CoreBundle::new("Player")).id();
    /// ```
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Access the system schedule for advanced configuration.
    ///
    /// # Why this system exists
    /// Advanced users and plugins need to inspect the schedule
    /// for debugging or performance analysis.
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    /// Access the system schedule mutably for adding systems.
    ///
    /// # Why this system exists
    /// Plugins and advanced configuration need to register
    /// systems with specific scheduling requirements.
    ///
    /// # Example: Adding a system
    /// ```
    /// use engine_core::app::Core;
    /// use bevy_ecs::prelude::*;
    /// 
    /// fn physics_system() {
    ///     // Physics logic here
    /// }
    /// 
    /// let mut app = Core::new();
    /// app.schedule_mut().add_systems(physics_system);
    /// ```
    pub fn schedule_mut(&mut self) -> &mut Schedule {
        &mut self.schedule
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{Transform, Name, CoreBundle, ComponentMetadata};

    #[test]
    fn app_creation_and_basic_operations() {
        let mut app = Core::new();
        assert!(app.world().entities().len() == 0);
        
        // Test that we can access world, schedule, and metadata
        let _world = app.world();
        let _schedule = app.schedule();
        let _metadata = app.component_metadata();
        let _world_mut = app.world_mut();
        let _schedule_mut = app.schedule_mut();
        let _metadata_mut = app.component_metadata_mut();
    }

    #[test]
    fn spawn_and_query_entities() {
        let mut app = Core::default();
        
        // Spawn entity with CoreBundle
        let entity = app.world_mut().spawn(CoreBundle::new("Test Entity")).id();
        
        // Query entities with Transform
        let mut query = app.world_mut().query::<&Transform>();
        let transforms: Vec<_> = query.iter(app.world()).collect();
        assert_eq!(transforms.len(), 1);
        
        // Query entities with Name
        let mut name_query = app.world_mut().query::<&Name>();
        let names: Vec<_> = name_query.iter(app.world()).collect();
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].as_str(), "Test Entity");
        
        // Verify the entity exists
        assert!(app.world().get_entity(entity).is_ok());
    }

    #[test]
    fn multiple_entities_with_components() {
        let mut app = Core::default();
        
        // Spawn multiple entities with different component combinations
        let entity1 = app.world_mut().spawn(CoreBundle::new("Entity 1")).id();
        let entity2 = app.world_mut().spawn(Transform::default()).id(); // Only Transform
        let _entity3 = app.world_mut().spawn_empty().id(); // No components
        
        // Query only entities with Transform
        let mut query = app.world_mut().query::<&Transform>();
        let transforms: Vec<_> = query.iter(app.world()).collect();
        assert_eq!(transforms.len(), 2); // entity1 and entity2
        
        // Query only entities with Name
        let mut name_query = app.world_mut().query::<&Name>();
        let names: Vec<_> = name_query.iter(app.world()).collect();
        assert_eq!(names.len(), 1); // Only entity1
        
        // Verify specific entities have expected components
        assert!(app.world().get::<Transform>(entity1).is_some());
        assert!(app.world().get::<Name>(entity1).is_some());
        assert!(app.world().get::<Transform>(entity2).is_some());
        assert!(app.world().get::<Name>(entity2).is_none());
    }

    #[test]
    fn component_metadata_registration() {
        let mut app = Core::new();
        
        // Verify core components have metadata
        assert!(app.component_metadata().get::<Transform>().is_some());
        assert!(app.component_metadata().get::<Name>().is_some());
        
        // Register custom component metadata
        #[derive(Debug, Clone)]
        struct Health {
            current: f32,
            max: f32,
        }
        
        app.register_component_metadata::<Health>(
            ComponentMetadata::new("Health")
                .with_description("Entity health points")
                .with_icon("❤️")
                .with_category("Gameplay")
        );
        
        // Verify custom metadata was registered
        let health_meta = app.component_metadata().get::<Health>();
        assert!(health_meta.is_some());
        assert_eq!(health_meta.unwrap().name, "Health");
        assert_eq!(health_meta.unwrap().icon, Some("❤️"));
    }

    #[test]
    fn app_update_runs_schedule() {
        let mut app = Core::new();
        
        // Add a system that modifies a resource
        use bevy_ecs::prelude::*;
        
        #[derive(Resource, Default)]
        struct Counter(pub i32);
        
        fn increment_counter(mut counter: ResMut<Counter>) {
            counter.0 += 1;
        }
        
        app.world_mut().insert_resource(Counter::default());
        app.schedule_mut().add_systems(increment_counter);
        
        // Verify counter starts at 0
        assert_eq!(app.world().resource::<Counter>().0, 0);
        
        // Run update and verify system executed
        app.update();
        assert_eq!(app.world().resource::<Counter>().0, 1);
        
        // Run again to verify it continues working
        app.update();
        assert_eq!(app.world().resource::<Counter>().0, 2);
    }

    #[test]
    fn metadata_registry_categories() {
        let app = Core::default();
        let categories = app.component_metadata().by_category();
        
        // Verify core components are properly categorized
        assert!(categories.contains_key("Spatial")); // Transform
        assert!(categories.contains_key("Identity")); // Name
        assert!(categories.contains_key("Physics")); // Velocity
    }

    #[test]
    fn plugin_metadata_registration() {
        use crate::plugin::Plugin;
        
        #[derive(Debug, Clone)]
        struct TestPlugin;
        
        #[derive(Debug, Clone)]
        struct CustomComponent(i32);
        
        impl Plugin for TestPlugin {
            fn build(&self, app: &mut Core) {
                app.register_component_metadata::<CustomComponent>(
                    ComponentMetadata::new("Custom Component")
                        .with_description("A test component")
                        .with_icon("🔧")
                        .with_category("Testing")
                );
            }
        }
        
        let mut app = Core::new();
        app.add_plugin(TestPlugin);
        
        // Verify plugin registered metadata
        let metadata = app.component_metadata().get::<CustomComponent>();
        assert!(metadata.is_some());
        assert_eq!(metadata.unwrap().name, "Custom Component");
        assert_eq!(metadata.unwrap().category, Some("Testing"));
    }
}