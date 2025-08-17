use bevy_ecs::{entity::Entity, prelude::{Schedule, World}};
use crate::plugin::Plugin;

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
/// - Provides clean separation between runtime and editor concerns
///
/// # Example: Spawning and querying entities
/// ```
/// use engine_core::app::Core;
/// use engine_core::components::transform::Transform;
///
/// let mut app_core = Core::default();
///
/// // Spawn an entity with Transform component
/// let entity = app_core.world_mut().spawn(Transform::default()).id();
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
}

impl Default for Core {
    fn default() -> Self {
        Self {
            world: World::new(),
            schedule: Schedule::default(),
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
    /// and configure application behavior through a clean API.
    ///
    /// # Example: Adding a plugin
    /// ```
    /// use engine_core::app::Core;
    /// use engine_core::plugin::Plugin;
    /// 
    /// struct PhysicsPlugin;
    /// impl Plugin for PhysicsPlugin {
    ///     fn build(&self, app: &mut Core) {
    ///         // Register physics systems
    ///     }
    /// }
    /// 
    /// let mut app = Core::new();
    /// app.add_plugin(PhysicsPlugin);
    /// ```
    pub fn add_plugin<P: Plugin>(&mut self, plugin: P) -> &mut Self {
        plugin.build(self);
        self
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
    /// use engine_core::components::transform::Transform;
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
    /// use engine_core::components::transform::Transform;
    /// 
    /// let mut app = Core::default();
    /// let entity = app.world_mut().spawn(Transform::default()).id();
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
    use crate::components::transform::Transform;

    #[test]
    fn app_creation_and_basic_operations() {
        let mut app = Core::new();
        assert!(app.world().entities().len() == 0);
        
        // Test that we can access world and schedule
        let _world = app.world();
        let _schedule = app.schedule();
        let _world_mut = app.world_mut();
        let _schedule_mut = app.schedule_mut();
    }

    #[test]
    fn spawn_and_query_entities() {
        let mut app = Core::default();
        
        // Spawn entity with Transform component
        let entity = app.world_mut().spawn(Transform::default()).id();
        
        // Query entities with Transform
        let mut query = app.world_mut().query::<&Transform>();
        let transforms: Vec<_> = query.iter(app.world()).collect();
        assert_eq!(transforms.len(), 1);
        
        // Verify the entity exists
        assert!(app.world().get_entity(entity).is_ok());
    }

    #[test]
    fn multiple_entities_with_components() {
        let mut app = Core::default();
        
        // Spawn multiple entities
        let entity1 = app.world_mut().spawn(Transform::default()).id();
        let entity2 = app.world_mut().spawn(Transform::default()).id();
        let _entity3 = app.world_mut().spawn_empty().id(); // No Transform
        
        // Query only entities with Transform
        let mut query = app.world_mut().query::<&Transform>();
        let transforms: Vec<_> = query.iter(app.world()).collect();
        assert_eq!(transforms.len(), 2);
        
        // Verify specific entities have Transform
        assert!(app.world().get::<Transform>(entity1).is_some());
        assert!(app.world().get::<Transform>(entity2).is_some());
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
}