import {
    Body,
    ClassSerializerInterceptor,
    Controller,
    Delete,
    Get,
    Param,
    Patch,
    Post,
    UnauthorizedException,
    UseInterceptors,
} from '@nestjs/common';
import {
    CommonParamDto,
    OwnershipScope,
    ProcessCommonFind,
} from '@lumivyatechnology/nest-core';
import { TenantAccessService } from '../../tenancy/services/tenant.access.service';
import { AddItemCategoryDto } from '../dtos/add.item.category.dto';
import { ItemCategoryFindDto } from '../dtos/item.category.find.dto';
import { ItemCategoryListFilterDto } from '../dtos/item.category.list.filter.dto';
import { ItemCategoryEntity } from '../entities/item.category.entity';
import { itemCategoryFindConfig } from '../libraries/item.category.find.config';
import { ProcessItemCategoryData } from '../libraries/process.item.category.data';
import { ProcessItemCategoryList } from '../libraries/process.item.category.list';
import { TenantItemCategoryService } from '../services/tenant.item.category.service';

@Controller('tenant/item-categories')
export class TenantItemCategoryController {
    constructor(
        private readonly tenantItemCategoryService: TenantItemCategoryService,
        private readonly tenantAccessService: TenantAccessService,
    ) {}

    @Post('search')
    async search(@Body() body: ItemCategoryListFilterDto) {
        const tenant = await this.tenantAccessService.validateAccess();

        return new ProcessItemCategoryList(
            OwnershipScope.for('tenant_id', tenant.id),
        ).process(body);
    }

    @Post('find')
    async find(@Body() body: ItemCategoryFindDto) {
        const tenant = await this.tenantAccessService.validateAccess();

        return new ProcessCommonFind(
            ItemCategoryEntity,
            itemCategoryFindConfig(OwnershipScope.for('tenant_id', tenant.id)),
        ).process(body);
    }

    @Post()
    async create(@Body() body: AddItemCategoryDto) {
        const tenant = await this.tenantAccessService.validateAccess();

        return new ProcessItemCategoryData(
            OwnershipScope.for('tenant_id', tenant.id),
        ).process(body);
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Get(':id')
    async show(@Param() params: CommonParamDto) {
        const tenant = await this.tenantAccessService.validateAccess();

        const record = await ItemCategoryEntity.first(params.id, {
            relations: [],
        });
        if (!OwnershipScope.for('tenant_id', tenant.id).owns(record))
            throw new UnauthorizedException();

        return record;
    }

    @Patch(':id/activate')
    @UseInterceptors(ClassSerializerInterceptor)
    async activate(@Param() params: CommonParamDto) {
        const tenant = await this.tenantAccessService.validateAccess();

        return this.tenantItemCategoryService.updateActiveStatus(
            params.id,
            tenant.id,
            true,
        );
    }

    @Patch(':id/deactivate')
    @UseInterceptors(ClassSerializerInterceptor)
    async deactivate(@Param() params: CommonParamDto) {
        const tenant = await this.tenantAccessService.validateAccess();

        return this.tenantItemCategoryService.updateActiveStatus(
            params.id,
            tenant.id,
            false,
        );
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Delete(':id')
    async remove(@Param() params: CommonParamDto) {
        const tenant = await this.tenantAccessService.validateAccess();

        const record = await ItemCategoryEntity.first(params.id);
        if (!OwnershipScope.for('tenant_id', tenant.id).owns(record))
            throw new UnauthorizedException();

        return record.softDelete();
    }
}
