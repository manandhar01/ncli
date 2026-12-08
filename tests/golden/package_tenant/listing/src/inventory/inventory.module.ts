import { Module } from '@nestjs/common';
import { TypeOrmModule } from '@nestjs/typeorm';
import { TenancyModule } from '../tenancy/tenancy.module';
import { inventoryModuleComponents } from './inventory.module.components';

const { controllers, entities, jobs, services, strategies, subscribers } =
    inventoryModuleComponents;

@Module({
    imports: [TypeOrmModule.forFeature(entities), TenancyModule],
    providers: [...jobs, ...services, ...strategies, ...subscribers],
    exports: [TypeOrmModule, ...jobs, ...services],
    controllers,
})
export class InventoryModule {}
